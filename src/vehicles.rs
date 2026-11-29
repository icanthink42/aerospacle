use super::{Catalog, Engine};
use axum::{
    Json,
    extract::{Path, State},
    http::{StatusCode, header},
};
use include_dir::{Dir, include_dir};
use serde::Serialize;
use std::sync::Arc;

struct Vehicle {
    id: &'static str,
    name: &'static str,
    catalog_names: &'static [&'static str],
}

macro_rules! vehicle {
    ($id:literal, $name:literal $(, $related:literal)*) => {
        Vehicle {
            id: $id,
            name: $name,
            catalog_names: &[$name $(, $related)*],
        }
    };
}

const VEHICLES: &[Vehicle] = &[
    vehicle!(
        "saturn-v",
        "Saturn V",
        "Apollo Service Module",
        "Apollo Lunar Module",
        "Saturn V nuclear upper stage (proposed)"
    ),
    vehicle!("falcon-9", "Falcon 9"),
    vehicle!("space-shuttle", "Space Shuttle"),
    vehicle!("atlas-v", "Atlas V"),
    vehicle!("ariane-5", "Ariane 5"),
    vehicle!("sls", "Space Launch System"),
    vehicle!("falcon-heavy", "Falcon Heavy"),
    vehicle!("delta-iv", "Delta IV"),
    vehicle!("soyuz", "Soyuz"),
    vehicle!("vulcan", "Vulcan Centaur"),
    vehicle!("saturn-ib", "Saturn IB"),
    vehicle!("saturn-i", "Saturn I"),
    vehicle!("falcon-1", "Falcon 1"),
    vehicle!("atlas-iii", "Atlas III"),
    vehicle!("atlas-centaur", "Atlas-Centaur"),
    vehicle!("ariane-3", "Ariane 3"),
    vehicle!("ariane-4", "Ariane 4"),
    vehicle!("antares", "Antares 100"),
    vehicle!("soyuz-21v", "Soyuz-2.1v"),
    vehicle!("sputnik", "R-7 / Sputnik", "R-7", "Sputnik"),
    vehicle!("vostok", "Vostok"),
    vehicle!("electron", "Electron", "Photon"),
    vehicle!("new-glenn", "New Glenn"),
    vehicle!("new-shepard", "New Shepard"),
    vehicle!("starship", "Starship"),
    vehicle!("ariane-6", "Ariane 6"),
    vehicle!("vega-c", "Vega-C"),
    vehicle!("terran-1", "Terran 1"),
    vehicle!("h-iia", "H-IIA"),
    vehicle!("h-iib", "H-IIB"),
    vehicle!("h3", "H3"),
    vehicle!("long-march-5", "Long March 5"),
    vehicle!("long-march-6", "Long March 6"),
    vehicle!("long-march-7", "Long March 7"),
    vehicle!("long-march-8", "Long March 8"),
    vehicle!("molniya", "Molniya"),
    vehicle!("angara", "Angara"),
    vehicle!("antares-230", "Antares 230"),
    vehicle!("neutron", "Neutron"),
    vehicle!("dragon", "Dragon"),
    vehicle!("starlink", "Starlink"),
    vehicle!("blue-moon", "Blue Moon"),
    vehicle!(
        "nasa-electric",
        "NASA solar electric missions",
        "Deep Space 1",
        "Dawn",
        "DART",
        "Psyche"
    ),
    vehicle!("eutelsat-172b", "Eutelsat 172B"),
    vehicle!("bepicolombo", "BepiColombo"),
    vehicle!("voyager", "Voyager and Cassini", "Voyager", "Cassini"),
    vehicle!("ad-astra", "Ad Astra ground demonstrators"),
    vehicle!("aggregat-a2", "Aggregat A2"),
    vehicle!(
        "aggregat-a3-a5",
        "Aggregat A3 / A5",
        "Aggregat A3",
        "Aggregat A5"
    ),
    vehicle!("aggregat-a4", "Aggregat A4 (V-2)"),
    vehicle!("x-15", "X-15"),
    vehicle!("black-arrow", "Black Arrow"),
    vehicle!("mercury-redstone", "Mercury-Redstone", "Mercury spacecraft"),
    vehicle!("mercury-atlas", "Mercury-Atlas", "Mercury spacecraft"),
    vehicle!("little-joe", "Mercury Little Joe"),
    vehicle!("gemini-titan", "Gemini-Titan II", "Gemini spacecraft"),
    vehicle!("gemini-agena", "Gemini Atlas-Agena"),
    vehicle!("slv3", "SLV-3"),
    vehicle!("aslv", "ASLV"),
    vehicle!("pslv", "PSLV"),
    vehicle!("gslv", "GSLV Mk I / II", "GSLV Mk I", "GSLV Mk II"),
    vehicle!("lvm3", "LVM3", "LVM3 SC120 upgrade (planned)"),
    vehicle!("sslv", "SSLV"),
    vehicle!("insat", "INSAT-2A"),
    vehicle!("mars-orbiter", "Mars Orbiter Mission"),
    vehicle!(
        "chandrayaan",
        "Chandrayaan",
        "Chandrayaan-1",
        "Chandrayaan-2",
        "Chandrayaan-3"
    ),
    vehicle!("vikram-s", "Vikram-S"),
    vehicle!("vikram-1", "Vikram-1"),
    vehicle!("agnibaan", "Agnibaan SOrTeD"),
    vehicle!("energia", "Energia"),
    vehicle!("sntp", "SNTP upper stage (proposed)"),
];

#[derive(Serialize)]
pub struct VehicleCard {
    photo_caption: Option<&'static str>,
    name: &'static str,
    photo: Option<String>,
    engines: Vec<EngineCard>,
}

#[derive(Serialize)]
struct EngineCard {
    id: &'static str,
    name: &'static str,
    role: &'static str,
    maker: &'static str,
    context: Option<String>,
    unflown: bool,
    photo: Option<String>,
}

pub async fn list(State(catalog): State<Arc<Catalog>>) -> Json<Vec<VehicleCard>> {
    Json(
        VEHICLES
            .iter()
            .map(|vehicle| VehicleCard {
                name: vehicle.name,
                photo_caption: match vehicle.id {
                    "neutron" => Some("Neutron concept rendering"),
                    "eutelsat-172b" => Some("Spacecraft illustration"),
                    "voyager" => Some("Voyager illustration"),
                    "nasa-electric" => Some("Dawn spacecraft model"),
                    "sntp" => Some("Sandia research facility"),
                    "ad-astra" => Some("VASIMR ground test hardware"),
                    "aggregat-a2" => Some("A2 museum replica"),
                    "aggregat-a3-a5" => Some("A3 at Kummersdorf"),
                    _ => None,
                },
                photo: photos_url(&VEHICLE_PHOTOS, "vehicles", vehicle.id),
                engines: catalog
                    .engines
                    .iter()
                    .filter_map(|engine| {
                        let platforms: Vec<_> = vehicle.matches(engine).collect();
                        if platforms.is_empty() {
                            return None;
                        }
                        Some(EngineCard {
                            id: engine.id,
                            name: engine.name,
                            role: engine.role,
                            maker: engine.maker,
                            context: (platforms != [vehicle.name] && vehicle.id != "sputnik")
                                .then(|| platforms.join(", ")),
                            unflown: engine.year.is_none(),
                            photo: engine_photo_url(engine.id),
                        })
                    })
                    .collect(),
            })
            .collect(),
    )
}

static VEHICLE_PHOTOS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/static/vehicles");
static ENGINE_PHOTOS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/static/engines");
static STAGE_PHOTOS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/static/stages");

impl Vehicle {
    fn matches(&self, engine: &Engine) -> impl Iterator<Item = &'static str> {
        self.catalog_names
            .iter()
            .copied()
            .filter(|name| engine.vehicles.contains(name))
    }
}

pub fn search_photo(engine: &Engine) -> (Option<String>, bool) {
    if let Some(photo) = engine_photo_url(engine.id) {
        return (Some(photo), false);
    }
    let photo = VEHICLES
        .iter()
        .filter(|vehicle| vehicle.matches(engine).next().is_some())
        .find_map(|vehicle| photos_url(&VEHICLE_PHOTOS, "vehicles", vehicle.id));
    let contextual = photo.is_some();
    (photo, contextual)
}

fn photos_url(dir: &Dir<'_>, route: &str, id: &str) -> Option<String> {
    dir.get_file(format!("{id}.webp"))
        .map(|_| format!("/{route}/{id}"))
}

fn engine_photo_url(id: &str) -> Option<String> {
    photos_url(&ENGINE_PHOTOS, "engines", id)
}

type PhotoResponse = ([(header::HeaderName, &'static str); 1], &'static [u8]);

fn serve_photo(dir: &Dir<'static>, id: &str) -> Result<PhotoResponse, StatusCode> {
    let photo = dir
        .get_file(format!("{id}.webp"))
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(([(header::CONTENT_TYPE, "image/webp")], photo.contents()))
}

pub async fn photo(Path(id): Path<String>) -> Result<PhotoResponse, StatusCode> {
    serve_photo(&VEHICLE_PHOTOS, &id)
}

pub async fn engine_photo(Path(id): Path<String>) -> Result<PhotoResponse, StatusCode> {
    serve_photo(&ENGINE_PHOTOS, &id)
}

pub async fn stage_photo(Path(id): Path<String>) -> Result<PhotoResponse, StatusCode> {
    serve_photo(&STAGE_PHOTOS, &id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_platform_is_browsable_and_every_card_has_an_engine_and_image() {
        let catalog = Catalog::load();
        let mut platforms = HashSet::new();
        for card in VEHICLES {
            assert!(
                catalog
                    .engines
                    .iter()
                    .any(|e| card.matches(e).next().is_some()),
                "{}",
                card.name
            );
            assert!(
                photos_url(&VEHICLE_PHOTOS, "vehicles", card.id).is_some(),
                "{}",
                card.id
            );
            platforms.extend(card.catalog_names.iter().copied());
        }
        let mut ids = HashSet::new();
        for engine in &catalog.engines {
            assert!(ids.insert(engine.id), "duplicate engine {}", engine.id);
            assert!(!engine.maker.trim().is_empty(), "{}", engine.id);
            assert!(
                engine
                    .role
                    .split(" / ")
                    .all(|r| matches!(r, "Booster" | "First" | "Second" | "Spacecraft")),
                "{}",
                engine.id
            );
            for platform in &engine.vehicles {
                assert!(platforms.contains(platform), "{}: {platform}", engine.id);
            }
            assert!(search_photo(engine).0.is_some(), "{}", engine.id);
        }
    }
}
