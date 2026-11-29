# Aerospacle

A daily rocket-engine guessing game built with Rust and Axum. Run `cargo run` and open <http://127.0.0.1:3000>. Set `AEROSPACLE_ADDR` to change the bind address.

On Vercel, import this repository with the Other framework preset and default build settings. The Rust function in `api/game.rs` serves the same routes as the local server.

You get six guesses per daily puzzle. The puzzle changes at midnight Pacific time, and a countdown shows the time until the next one. Fuel, oxidizer, cycle, stage, manufacturer, country, and shared vehicle are match clues. Booster covers auxiliary boosters. First covers the main first or core stage. Second groups upper stages, including third and kick stages. Spacecraft covers onboard propulsion, landing, and escape. A stage clue matches when the engines share any group. First-flight year shows an arrow toward the answer. “Not flowned” sorts after every year and matches itself. Progress is stored in the browser.

Select **Endless** for unlimited six-guess rounds. After each win or loss, select **Next engine** to continue. Endless cycles through the catalog in a shuffled order and saves your current round separately from the daily puzzle.

The [starter catalog](data/engines.tsv) contains 96 engines and thrusters, covering boosters, upper stages, spacecraft, and ground demonstrators. Entries may represent engine families. Years refer to the earliest launch carrying the listed family.

Search ignores punctuation, spacing, and case. Longer aliases allow small typos when the closest match is unique. Shared vehicle names appear as multiple choices. Suggestions show the alias that matched your query.

Daily draws from the catalog rows scheduled for that Pacific date. Appended engines are immediately available to guess and to new Endless runs. To include them in future Daily answers, run `python3 scripts/schedule-engines.py` and commit the updated [daily pool schedule](data/daily-pools.tsv) with the catalog. The script schedules additions for the next Pacific midnight or the latest planned expansion, whichever is later. Deploy before that midnight. If a release is delayed past its scheduled date, move its unpublished expansion to a future date before deploying.

To add an engine, append a catalog row with a stable lowercase alphanumeric ID. Preserve row order for saved games. Register each new vehicle name in the picker and supply its card image. List multiple vehicles and aliases using semicolons. Leave first flight blank for unflown engines. Useful catalog references include [NASA’s Saturn V first-stage overview](https://science.nasa.gov/3d-resources/saturn-v-stage-1/), [NASA’s RL10 history](https://spinoff.nasa.gov/node/10990), and [SpaceX’s Falcon 9 engine overview](https://www.spacex.com/vehicles/falcon-9/).

Search by engine alias or use the vehicle carousel. Use the side arrows to page through three cards at a time. Pick a vehicle or spacecraft to see its engines, then pick an engine to fill the guess field. Saturn V also includes the engines on the Apollo spacecraft it carried. Every vehicle group has an image. Engine cards and search results show an engine photo when available and otherwise use a vehicle photo. [Vehicle image sources](static/vehicles/SOURCES.md) and [engine image sources](static/engines/SOURCES.md) are listed in the workspace.

References for recent additions include [Rocket Lab’s Electron overview](https://rocketlabcorp.com/launch/electron/), [Rocket Lab’s Neutron overview](https://rocketlabcorp.com/launch/neutron/), [Blue Origin’s New Glenn first-flight report](https://www.blueorigin.com/missions/ng-1), [SpaceX’s Dragon overview](https://www.spacex.com/vehicles/dragon/), and [NASA’s report on Ad Astra’s VASIMR demonstrator](https://ntrs.nasa.gov/citations/20180007411).

Country flags use [flag-icons](https://github.com/lipis/flag-icons) under the included [MIT license](static/flags/LICENSE). The historical Soviet Union flag is from [Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Flag_of_the_Soviet_Union.svg).

## Catalog coverage notes

The H-IIA card includes its optional Castor IVA-XL strap-on booster. H-IIA and H-IIB share the LE-7A, LE-5B, and SRB-A motor families. [JAXA engine overview](https://www.jaxa.jp/projects/rockets/h2a/engine/index_j.html) · [JAXA booster selection](https://www.jaxa.jp/press/nasda/2001/h2af2junbi_011022_j.html) · [JAXA SRB-A flight history](https://www.rocket.jaxa.jp/rocket/engine/srba/)

New Shepard’s escape motor first flew in the 2012 pad escape test. The fuel clue uses the FAA’s HTPB designation. The oxidizer is listed as unknown. Both Shuttle RCS entries use Marquardt as their original supplier. [Aerojet flight announcement](https://www.spacefoundation.org/2012/10/25/aerojet-motor-plays-key-role-in-successful-blue-origin-pad-escape-test/) · [FAA environmental assessment](https://www.faa.gov/about/office_org/headquarters_offices/ast/media/Blue_Origin_Supplemental_EA_and_FONSI.pdf) · [NASA Shuttle thruster overview](https://ntrs.nasa.gov/api/citations/19910018886/downloads/19910018886.pdf)

The Long March 6, 7, and 8 cards cover the base launchers. For the Long March 6 third stage, the catalog uses the ITU handbook’s YF-50E designation and CASC’s single-engine description. The cycle clue uses the broader “Chemical” category. [ITU handbook draft, table 7.1.2-11](https://newspaceeconomy.ca/wp-content/uploads/2023/06/itu-handbook-for-small-satellites-draft-october-2022.pdf) · [CASC Long March 6](https://file.spacechina.com/n25/n146/n238/n12985/c1043784/content.html) · [CNSA Long March 8](https://www.cnsa.gov.cn/english/n6465652/n6465653/c6810962/content.html)

Eutelsat 172B flew the SPT-140D in 2017. DART carried MR-103G thrusters alongside NEXT-C. Cassini’s main engines belong to the R-4D family. [Airbus propulsion paper](https://electricrocket.org/IEPC/IEPC_2017_53.pdf) · [DART final technical report](https://ntrs.nasa.gov/citations/20230015804) · [Aerojet R-4D history](https://iafastro.directory/iac/paper/id/8239/abstract-pdf/IAC-10.C4.1.6.brief.pdf)

Molniya includes the RD-0107 third-stage engine, Soyuz-2.1v includes its RD-0110R steering engine, and Angara includes the RD-0124 upper-stage family. [KBKhA engine history](https://kbkha.ru/en/o-kompanii/istoriya/) · [ILS Angara 1.2 brochure](https://www.ilslaunch.com/wp-content/uploads/pdf/Angara12-Brochure.pdf)

The Aggregat entries cover three engines developed under Nazi Germany. Walther Zarges built the A2 motor flown by Max and Moritz in 1934. The A3 first flew in 1937 and the A5 reused its engine. The A4, later called the V-2, first flew in 1942. For the A3/A5 and A4, the maker clue credits the development program, German Army Ordnance (Heereswaffenamt). Concentration camp prisoners were forced to build V-2s at Mittelwerk. [Smithsonian A2 motor record](https://airandspace.si.edu/collection-objects/model-rocket-motor-liquid-fuel-2-cutaway/nasm_A19731634000) · [Kummersdorf museum chronology](https://www.militaermuseum-kummersdorf.de/Zeittafel) · [Smithsonian A3/A5 oral history](https://www.si.edu/media/NASM/NASM-NASM_AudioIt-000003189DOCS-000001.pdf) · [Peenemünde museum chronology](https://museum-peenemuende.de/zeitreise/chronik/)

Energia’s RD-0120 first flew in 1987. The game groups the core under **First**. “Energia second stage” also finds the engine using the launcher’s own stage numbering. [KBKhA RD-0120 overview](https://kbkha.ru/deyatel-nost/raketnye-dvigateli-dlya-kosmicheskoy-otrasli/raketnye-dvigateli-ao-kbha/rd0120/)

The RD-0146 family includes the RD-0146D and RD-0146D-1 variants developed for Angara’s planned KVTK upper stage. Its first firing in 2001 was a ground test, so the first-flight clue is “Not flowned.” [KBKhA engine family](https://kbkha.ru/deyatel-nost/raketnye-dvigateli-dlya-kosmicheskoy-otrasli/raketnye-dvigateli-ao-kbha/rd0146-rd0146d-rd0146d-1/) · [KBKhA history](https://kbkha.ru/en/o-kompanii/istoriya/)
