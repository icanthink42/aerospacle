mod vehicles;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::Html,
    routing::{get, post},
};
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use chrono_tz::{America::Los_Angeles, Tz};
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, collections::HashSet, sync::Arc};

const MAX_GUESSES: usize = 6;
const FIRST_PUZZLE_DAY: u64 = 20_785; // November 28, 2026
const ORIGINAL_ENGINE_COUNT: usize = 81;

#[derive(Serialize)]
struct Engine {
    id: &'static str,
    name: &'static str,
    fuel: &'static str,
    oxidizer: &'static str,
    cycle: &'static str,
    role: &'static str,
    maker: &'static str,
    country: &'static str,
    vehicles: Vec<&'static str>,
    year: Option<u16>,
    aliases: Vec<&'static str>,
}

impl Engine {
    fn parse(line: &'static str) -> Self {
        let fields: Vec<_> = line.split('|').collect();
        assert_eq!(fields.len(), 11, "invalid engine row: {line}");
        Self {
            id: fields[0],
            name: fields[1],
            fuel: fields[2],
            oxidizer: fields[3],
            cycle: fields[4],
            role: fields[5],
            maker: fields[6],
            country: fields[7],
            vehicles: fields[8].split(';').collect(),
            year: (!fields[9].is_empty()).then(|| fields[9].parse().expect("first flight year")),
            aliases: fields[10].split(';').collect(),
        }
    }
}

fn normalize(value: &str) -> String {
    value
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

struct SearchName {
    normalized: String,
    alias: Option<String>,
}

struct Catalog {
    engines: Vec<Engine>,
    names: Vec<Vec<SearchName>>,
    daily_pools: Vec<(u64, usize)>,
}

impl Catalog {
    fn load() -> Self {
        let engines: Vec<_> = include_str!("../data/engines.tsv")
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(Engine::parse)
            .collect();
        let names = engines
            .iter()
            .map(|engine| {
                [engine.name, engine.id]
                    .into_iter()
                    .map(|name| (name, false))
                    .chain(
                        engine
                            .aliases
                            .iter()
                            .chain(&engine.vehicles)
                            .map(|&name| (name, true)),
                    )
                    .flat_map(|(name, alias)| {
                        let with_engine = if name.to_ascii_lowercase().ends_with("engine") {
                            name.to_owned()
                        } else {
                            format!("{name} engine")
                        };
                        [name.to_owned(), with_engine].map(|label| SearchName {
                            normalized: normalize(&label),
                            alias: alias.then_some(label),
                        })
                    })
                    .collect()
            })
            .collect();
        let mut daily_pools = Vec::new();
        for line in include_str!("../data/daily-pools.tsv").lines() {
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            let (date, count) = line.split_once('|').expect("invalid daily pool row");
            let day = date
                .parse::<NaiveDate>()
                .expect("Pacific date")
                .to_epoch_days() as u64;
            let count = count.parse::<usize>().expect("daily pool size");
            assert!((1..=engines.len()).contains(&count), "invalid pool: {line}");
            assert!(
                daily_pools
                    .last()
                    .is_none_or(|&(last_day, last_count)| { day > last_day && count > last_count }),
                "daily pools must grow in date order: {line}"
            );
            daily_pools.push((day, count));
        }
        assert_eq!(
            daily_pools.first(),
            Some(&(FIRST_PUZZLE_DAY, ORIGINAL_ENGINE_COUNT))
        );
        Self {
            engines,
            names,
            daily_pools,
        }
    }

    fn resolve(&self, input: &str) -> Option<(&Engine, Option<&str>)> {
        let guess = normalize(input);
        if guess.is_empty() {
            return None;
        }
        if let Some(engine) = self.engines.iter().find(|engine| engine.id == guess) {
            let typed = input.trim();
            let alias = if typed.eq_ignore_ascii_case(engine.id)
                || typed.eq_ignore_ascii_case(engine.name)
            {
                None
            } else {
                engine
                    .aliases
                    .iter()
                    .copied()
                    .find(|alias| alias.eq_ignore_ascii_case(typed))
            };
            return Some((engine, alias));
        }
        let mut matches = self
            .names
            .iter()
            .zip(&self.engines)
            .filter_map(|(names, engine)| {
                let (distance, name) = names
                    .iter()
                    .map(|name| {
                        let normalized = &name.normalized;
                        let distance = if guess == *normalized {
                            0
                        } else if guess.len() < 5
                            || !guess
                                .bytes()
                                .filter(u8::is_ascii_digit)
                                .eq(normalized.bytes().filter(u8::is_ascii_digit))
                        {
                            usize::MAX
                        } else {
                            strsim::damerau_levenshtein(&guess, normalized)
                        };
                        (distance, name)
                    })
                    .min_by_key(|entry| entry.0)?;
                Some((distance, engine, name.alias.as_deref()))
            })
            .collect::<Vec<_>>();
        matches.sort_by_key(|entry| entry.0);
        let (distance, engine, alias) = *matches.first()?;
        let budget = match guess.len() {
            0..=4 => 0,
            5..=12 => 1,
            _ => 2,
        };
        (distance <= budget && matches.get(1).is_none_or(|next| next.0 > distance))
            .then_some((engine, alias))
    }

    fn answer(&self, day: u64) -> &Engine {
        let count = self
            .daily_pools
            .iter()
            .rev()
            .find(|&&(start, _)| start <= day)
            .map_or(ORIGINAL_ENGINE_COUNT, |&(_, count)| count);
        &self.engines[(mix(day) % count as u64) as usize]
    }

    fn endless_answer(&self, round: EndlessRound) -> &Engine {
        let count = round
            .pool_size
            .map_or(ORIGINAL_ENGINE_COUNT, |size| size.get());
        let mut order: Vec<_> = self.engines.iter().take(count).enumerate().collect();
        order.sort_unstable_by_key(|(index, _)| mix((u64::from(round.seed) << 32) + *index as u64));
        order[(round.number.get() as usize - 1) % order.len()].1
    }
}

fn mix(value: u64) -> u64 {
    let mut seed = value.wrapping_add(0x9e3779b97f4a7c15);
    seed = (seed ^ (seed >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    seed = (seed ^ (seed >> 27)).wrapping_mul(0x94d049bb133111eb);
    seed ^ (seed >> 31)
}

fn daily_window(now: DateTime<Utc>) -> (u64, DateTime<Tz>) {
    let date = now.with_timezone(&Los_Angeles).date_naive();
    let next_midnight = date
        .succ_opt()
        .expect("next calendar date")
        .and_time(NaiveTime::MIN)
        .and_local_timezone(Los_Angeles)
        .single()
        .expect("Pacific midnight");
    (date.to_epoch_days() as u64, next_midnight)
}

async fn puzzle(State(catalog): State<Arc<Catalog>>) -> Json<serde_json::Value> {
    let now = Utc::now();
    let (today, next_midnight) = daily_window(now);
    Json(serde_json::json!({
        "day": today,
        "server_time_ms": now.timestamp_millis(),
        "resets_at_ms": next_midnight.timestamp_millis(),
        "number": today.saturating_sub(FIRST_PUZZLE_DAY) + 1,
        "max_guesses": MAX_GUESSES,
        "pool_size": catalog.engines.len(),
        "original_pool_size": ORIGINAL_ENGINE_COUNT,
    }))
}

#[derive(Deserialize)]
struct Search {
    q: String,
}

async fn search(
    State(catalog): State<Arc<Catalog>>,
    Query(search): Query<Search>,
) -> Json<serde_json::Value> {
    let query = normalize(&search.q);
    let resolved = (search.q.len() <= 120)
        .then(|| catalog.resolve(&search.q))
        .flatten();
    let mut matches: Vec<_> = catalog
        .engines
        .iter()
        .zip(&catalog.names)
        .filter_map(|(engine, names)| {
            if let Some((best, alias)) = resolved
                && best.id == engine.id
            {
                return Some((0, engine, alias));
            }
            let (rank, name) = names
                .iter()
                .filter_map(|name| {
                    let rank = if name.normalized == query {
                        1
                    } else if name.normalized.starts_with(&query) {
                        2
                    } else if name.normalized.contains(&query) {
                        3
                    } else {
                        return None;
                    };
                    Some((rank, name))
                })
                .min_by_key(|entry| entry.0)?;
            Some((rank, engine, name.alias.as_deref()))
        })
        .collect();
    matches.sort_by_key(|entry| entry.0);
    Json(serde_json::json!(
        matches
            .into_iter()
            .map(|(_, engine, alias)| {
                let (photo, contextual_photo) = vehicles::search_photo(engine);
                serde_json::json!({
                    "id": engine.id, "name": engine.name, "role": engine.role, "alias": alias, "unflown": engine.year.is_none(),
                    "photo": photo, "contextual_photo": contextual_photo,
                })
            })
            .collect::<Vec<_>>()
    ))
}

#[derive(Deserialize)]
struct EndlessRound {
    seed: u32,
    number: std::num::NonZeroU32,
    pool_size: Option<std::num::NonZeroUsize>,
}

#[derive(Deserialize)]
struct Play {
    day: Option<u64>,
    endless: Option<EndlessRound>,
    guesses: Vec<String>,
}

#[derive(Serialize)]
struct Clue {
    value: String,
    result: &'static str,
}

impl Clue {
    fn matching(value: impl ToString, matched: bool) -> Self {
        Self {
            value: value.to_string(),
            result: if matched { "match" } else { "miss" },
        }
    }
}

#[derive(Serialize)]
struct Row<'a> {
    id: &'a str,
    name: &'a str,
    clues: Vec<Clue>,
}

fn direction(order: Ordering) -> &'static str {
    match order {
        Ordering::Less => "lower",
        Ordering::Equal => "match",
        Ordering::Greater => "higher",
    }
}

fn first_flight(guess: Option<u16>, answer: Option<u16>) -> Clue {
    let sort_key = |year: Option<u16>| (year.is_none(), year);
    Clue {
        value: guess.map_or_else(|| "Not flowned".to_owned(), |year| year.to_string()),
        result: direction(sort_key(answer).cmp(&sort_key(guess))),
    }
}

fn compare<'a>(engine: &'a Engine, answer: &Engine) -> Row<'a> {
    Row {
        id: engine.id,
        name: engine.name,
        clues: vec![
            Clue::matching(engine.fuel, engine.fuel == answer.fuel),
            Clue::matching(engine.oxidizer, engine.oxidizer == answer.oxidizer),
            Clue::matching(engine.cycle, engine.cycle == answer.cycle),
            Clue::matching(
                engine.role,
                engine
                    .role
                    .split(" / ")
                    .any(|role| answer.role.split(" / ").any(|other| other == role)),
            ),
            Clue::matching(engine.maker, engine.maker == answer.maker),
            Clue::matching(engine.country, engine.country == answer.country),
            Clue::matching(
                engine.vehicles.join(", "),
                engine.vehicles.iter().any(|v| answer.vehicles.contains(v)),
            ),
            first_flight(engine.year, answer.year),
        ],
    }
}

async fn play(
    State(catalog): State<Arc<Catalog>>,
    Json(play): Json<Play>,
) -> Result<Json<serde_json::Value>, (StatusCode, &'static str)> {
    let (today, _) = daily_window(Utc::now());
    let answer = match (play.day, play.endless) {
        (Some(requested), None) if requested == today => catalog.answer(today),
        (None, Some(round)) => catalog.endless_answer(round),
        (Some(_), None) => {
            return Err((
                StatusCode::CONFLICT,
                "A new puzzle is available. Reload to play.",
            ));
        }
        _ => return Err((StatusCode::BAD_REQUEST, "Choose a daily or endless puzzle.")),
    };
    if play.guesses.len() > MAX_GUESSES {
        return Err((StatusCode::BAD_REQUEST, "Too many guesses."));
    }
    let mut seen = HashSet::new();
    let mut rows = Vec::new();
    let mut won = false;
    for guess in play.guesses {
        if won || guess.len() > 120 {
            return Err((StatusCode::BAD_REQUEST, "Invalid guess history."));
        }
        let (engine, _) = catalog.resolve(&guess).ok_or((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Choose an engine from the suggestions.",
        ))?;
        if !seen.insert(engine.id) {
            return Err((
                StatusCode::UNPROCESSABLE_ENTITY,
                "You already guessed that engine.",
            ));
        }
        won = engine.id == answer.id;
        rows.push(compare(engine, answer));
    }
    let finished = won || rows.len() == MAX_GUESSES;
    let result_image = finished.then(|| {
        let (url, vehicle) = vehicles::search_photo(answer);
        serde_json::json!({ "url": url, "vehicle": vehicle })
    });
    Ok(Json(serde_json::json!({
        "rows": rows,
        "won": won,
        "finished": finished,
        "answer": finished.then_some(answer.name),
        "answer_row": finished.then(|| compare(answer, answer)),
        "result_image": result_image,
    })))
}

static FLAGS: include_dir::Dir<'_> = include_dir::include_dir!("$CARGO_MANIFEST_DIR/static/flags");

async fn flag(
    Path(code): Path<String>,
) -> Result<([(header::HeaderName, &'static str); 1], &'static [u8]), StatusCode> {
    let image = FLAGS
        .get_file(format!("{code}.svg"))
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(([(header::CONTENT_TYPE, "image/svg+xml")], image.contents()))
}

pub fn router() -> Router {
    let catalog = Arc::new(Catalog::load());
    Router::new()
        .route(
            "/",
            get(|| async { Html(include_str!("../static/index.html")) }),
        )
        .route(
            "/style.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
                    include_str!("../static/style.css"),
                )
            }),
        )
        .route(
            "/game.js",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
                    include_str!("../static/game.js"),
                )
            }),
        )
        .route("/flags/{code}", get(flag))
        .route("/api/puzzle", get(puzzle))
        .route("/api/vehicles", get(vehicles::list))
        .route("/vehicles/{id}", get(vehicles::photo))
        .route("/engines/{id}", get(vehicles::engine_photo))
        .route("/stages/{id}", get(vehicles::stage_photo))
        .route("/api/search", get(search))
        .route("/api/play", post(play))
        .with_state(catalog)
}

#[cfg(test)]
mod tests {
    use super::{Catalog, Engine, compare, daily_window, first_flight, mix};
    use chrono::{DateTime, Duration, Utc};

    #[test]
    fn human_alias_can_normalize_to_the_saved_engine_id() {
        let catalog = Catalog::load();
        let (engine, alias) = catalog.resolve("Gemini retro").unwrap();
        assert_eq!(engine.id, "geminiretro");
        assert_eq!(alias, Some("Gemini retro"));
        assert_eq!(catalog.resolve(engine.id).unwrap().1, None);
    }

    #[test]
    fn catalog_growth_preserves_daily_answers_until_activation() {
        let mut catalog = Catalog::load();
        let &(last_day, count) = catalog.daily_pools.last().unwrap();
        catalog.engines.truncate(count);
        let next_count = (count + 1) as u64;
        // Pick a day where using the live catalog size would select the new engine.
        let today = (last_day..)
            .find(|day| mix(*day) % next_count == count as u64)
            .unwrap();
        let answer = catalog.answer(today);
        let saved_clues = serde_json::to_value(compare(&catalog.engines[0], answer)).unwrap();
        let original_id = answer.id;
        catalog.engines.push(Engine::parse(
            "example|Example engine|Hydrogen|Liquid oxygen|Expander|Second|Example maker|United States|Example vehicle||Example",
        ));
        assert_eq!(catalog.answer(today).id, original_id);

        catalog.daily_pools.push((today + 1, count + 1));
        let answer = catalog.answer(today);
        assert_eq!(answer.id, original_id);
        assert_eq!(
            serde_json::to_value(compare(&catalog.engines[0], answer)).unwrap(),
            saved_clues
        );
        for day in today + 1..today + 100 {
            assert_eq!(
                catalog.answer(day).id,
                catalog.engines[(mix(day) % next_count) as usize].id
            );
        }
    }

    #[test]
    fn daily_puzzle_changes_at_pacific_midnight_across_dst() {
        for (start, end) in [
            ("2026-03-08T08:00:00Z", "2026-03-09T07:00:00Z"),
            ("2026-11-01T07:00:00Z", "2026-11-02T08:00:00Z"),
        ] {
            let start: DateTime<Utc> = start.parse().unwrap();
            let end: DateTime<Utc> = end.parse().unwrap();
            let day = start.date_naive().to_epoch_days() as u64;
            let last_moment = Duration::milliseconds(1);
            let (previous, previous_reset) = daily_window(start - last_moment);
            assert_eq!(previous, day - 1);
            assert_eq!(previous_reset, start);
            for now in [start, end - last_moment] {
                let (current, reset) = daily_window(now);
                assert_eq!(current, day);
                assert_eq!(reset, end);
            }
            assert_eq!(daily_window(end).0, day + 1);
        }
    }

    #[test]
    fn first_flight_sorts_unflown_after_every_year() {
        assert_eq!(first_flight(Some(2025), None).result, "higher");
        assert_eq!(first_flight(None, Some(2025)).result, "lower");
        assert_eq!(first_flight(None, None).result, "match");
        assert_eq!(first_flight(None, None).value, "Not flowned");
        assert_eq!(first_flight(Some(2025), Some(2024)).result, "lower");
        assert_eq!(first_flight(Some(2025), Some(2025)).result, "match");
        assert_eq!(first_flight(Some(2025), Some(2026)).result, "higher");
    }
}
