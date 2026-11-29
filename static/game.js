const form = document.querySelector('#form');
const input = document.querySelector('#guess');
const submit = document.querySelector('#submit');
const suggestions = document.querySelector('#suggestions');
const status = document.querySelector('#status');
const rows = document.querySelector('#rows');
const columns = document.querySelector('thead tr').cells;
const date = document.querySelector('#date');
const previousCards = document.querySelector('#previous-cards');
const nextCards = document.querySelector('#next-cards');
const pickerRange = document.querySelector('#picker-range');
const pickerTitle = document.querySelector('#picker-title');
const pickerStatus = document.querySelector('#picker-status');
const pickerCards = document.querySelector('#picker-cards');
const allGroups = document.querySelector('#all-groups');
const icons = { match: '✓', miss: '×', higher: '↑', lower: '↓' };

const countryCodes = new Map([
  ['China', 'cn'],
  ['France', 'fr'],
  ['Germany', 'de'],
  ['Nazi Germany', 'de-historical'],
  ['India', 'in'],
  ['Italy', 'it'],
  ['Japan', 'jp'],
  ['New Zealand', 'nz'],
  ['Russia', 'ru'],
  ['Soviet Union', 'su'],
  ['Ukraine', 'ua'],
  ['United Kingdom', 'gb'],
  ['United States', 'us'],
]);

const propellantSymbols = new Map([
  ['Hydrogen', 'H₂'],
  ['Liquid oxygen', 'LOX'],
  ['Methane', 'CH₄'],
  ['Kerosene', 'RP-1'],
  ['Ethanol', 'EtOH'],
  ['Ammonia', 'NH₃'],
  ['Hydrogen peroxide', 'H₂O₂'],
  ['Aluminum', 'Al'],
  ['Xenon', 'Xe'],
  ['Argon', 'Ar'],
  ['Krypton', 'Kr'],
]);

let puzzle;
const endless = new URLSearchParams(location.search).get('mode') === 'endless';
const nextRoundButtons = document.querySelectorAll('.next-round');
let round;
let storageKey;
let history = [];
let searchVersion = 0;
const cardsPerPage = 3;
const browseModes = {
  vehicle: { back: 'All vehicles', groups: [] },
  role: { back: 'All stages', groups: [] },
  maker: { back: 'All makers', groups: [] },
};
let browseMode = browseModes.vehicle;
let groupPage = 0;
let enginePage = 0;
let selectedGroup;
let selectedEngine;

async function request(url, options) {
  const response = await fetch(url, options);
  if (!response.ok) throw new Error(await response.text());
  return response.json();
}

function play(guesses) {
  const target = endless ? { endless: round } : { day: puzzle.day };
  return request('/api/play', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ ...target, guesses }),
  });
}

const shortLabels = {
  'Aerozine 50': 'A-50', 'Hydrazine': 'N₂H₄', 'Monomethylhydrazine': 'MMH',
  'Ammonium perchlorate': 'AP', 'Dinitrogen tetroxide': 'NTO', 'Proprietary': 'PROP',
  'Gas-generator': 'GG', 'Fuel-rich staged combustion': 'FRSC',
  'Oxygen-rich staged combustion': 'ORSC', 'Full-flow staged combustion': 'FFSC',
  'Expander': 'EXP', 'Dual expander': 'DEXP', 'Expander bleed': 'EXB',
  'Electric pump-fed': 'EPF', 'Tap-off': 'TAP', 'Pressure-fed': 'PF',
  'Gridded ion': 'ION', 'Hall effect': 'HALL', 'RF plasma': 'RF',
  'Solid motor': 'SOL', 'Monopropellant': 'MONO', 'Chemical': 'CHEM',
  'Booster': 'B', 'First': '1', 'Second': '2', 'Spacecraft': 'SC',
  'Booster / First': 'B/1', 'First / Second': '1/2',
  'Pratt & Whitney': 'P&W', 'Rocketdyne': 'RDYN', 'Rocket Lab': 'RL',
  'SpaceX': 'SPX', 'Blue Origin': 'BO', 'Aerojet': 'AJ', 'Aerojet Rocketdyne': 'AJR',
  'NASA / Aerojet Rocketdyne': 'N/AJR', 'NASA / Hughes': 'N/H',
  'Northrop Grumman': 'NG', 'ArianeGroup': 'AG', 'Alliant Techsystems': 'ATK',
  'NPO Energomash': 'NPO-E', 'OKB-456': 'O-456', 'Ad Astra Rocket Company': 'AARC',
  'Apollo Lunar Module': 'LM', 'Apollo Service Module': 'SM', 'Space Shuttle': 'STS',
  'Space Launch System': 'SLS', 'Falcon 1': 'F1', 'Falcon 9': 'F9', 'Falcon Heavy': 'FH',
  'Saturn I': 'S-I', 'Saturn IB': 'S-IB', 'Saturn V': 'S-V', 'Atlas-Centaur': 'AC',
  'Atlas III': 'AT3', 'Atlas V': 'AT5', 'Delta IV': 'D-IV', 'New Glenn': 'NG',
  'New Shepard': 'NS', 'Deep Space 1': 'DS1', 'Vulcan Centaur': 'VC',
  'Walther Zarges': 'WZ', 'German Army Ordnance': 'HWA',
  'Aggregat A2': 'A2', 'Aggregat A3': 'A3', 'Aggregat A5': 'A5', 'Aggregat A4 (V-2)': 'V-2',
  'Nuclear thermal': 'NTP', 'SNTP upper stage (proposed)': 'SNTP',
  'Saturn V nuclear upper stage (proposed)': 'S-V', 'Grumman': 'GRUM',
  'Bristol Siddeley': 'BSEL', 'Bristol Aerojet': 'BAJ', 'Black Arrow': 'BA',
  'Booster / First / Second': 'B/1/2', 'Second / Spacecraft': '2/SC',
  'Solid propellant': 'SOL', 'Mixed oxides of nitrogen': 'MON',
  'Inhibited red fuming nitric acid': 'IRFNA', 'HEF-20': 'HEF20',
  'Atlantic Research Corporation': 'ARC', 'Grand Central Rocket Company': 'GCR',
  'Skyroot Aerospace': 'SKY', 'Agnikul Cosmos': 'AGK',
  'Mercury spacecraft': 'MERC', 'Mercury-Atlas': 'M-AT', 'Mercury-Redstone': 'M-RS',
  'Mercury Little Joe': 'LJOE', 'Gemini spacecraft': 'GEM', 'Gemini-Titan II': 'GT-II',
  'Gemini Atlas-Agena': 'GATV', 'Mars Orbiter Mission': 'MOM',
  'Chandrayaan-1': 'CY-1', 'Chandrayaan-2': 'CY-2', 'Chandrayaan-3': 'CY-3',
  'GSLV Mk I': 'GSLV1', 'GSLV Mk II': 'GSLV2', 'LVM3 SC120 upgrade (planned)': 'SC120',
  'INSAT-2A': 'IN-2A', 'Agnibaan SOrTeD': 'SORTD',
  'Plastic composite': 'COMP',
  'Reaction Motors': 'RMI', 'Bell Aircraft': 'BELL',
  'Not flowned': 'N/F', 'Unknown': 'N/A',
};

const engineLabels = {
  redstonea7: 'A-7', lr87aj7: 'LR87', lr91aj7: 'LR91',
  mercuryretro: 'TE316', mercuryrcs: 'MRCS', mercuryposi: 'POSI', mercuryjettison: 'JETT', mercuryles: 'LES',
  ljpollux: 'POLL', ljcastor: 'CAST', ljrecruit: 'RECR', geminioams: 'OAMS', geminircs: 'GRCS', geminiretro: 'TE385',
  bell8247: '8247', bell8250: '8250', slvs1: 'S1', slvs2: 'S2', slvs3: 'S3', slvs4: 'S4',
  aslvas0: 'AS0', aslvas1: 'AS1', aslvas2: 'AS2', aslvas3: 'AS3', aslvas4: 'AS4',
  ce75: 'CE7.5', ce20: 'CE20', se2000: 'SE2K', vtm50: 'VTM', lam440: 'LAM', isro22n: '22N',
  vikram800: '800N', vikram58: '58N', kalam80: 'K80', kalam1200: 'K1200', kalam250: 'K250',
  kalam100: 'K100', skyrootraman: 'RAMAN', agnilet: 'AGNL',
  gamma8: 'G8', gamma2: 'G2', waxwing: 'WAX',
  xlr11pair: 'XLR11', xlr99: 'XLR99', x15thrusters: 'RCS',
  s5400: '11D33', nerva: 'NERVA', timberwind: 'TW',
  aggregata2: 'A2', aggregata3: 'A3/5', aggregata4: 'V-2',
  ccesrm: 'CCE', castor4axl: '4A-XL', r1e: 'R-1E', srba: 'SRB-A',
  rd0107: '0107', rd0110r: '0110R', rd0120: '0120', rd0146: '0146',
  merlinsl: 'MSL', merlinvac: 'MVAC', vulcain2: 'VUL-2', vulcain21: 'V2.1',
  aj1040: 'OMS', shuttlercs: 'RCS', slsbooster: 'SLS-B', gem63xl: '63XL',
  viking4: 'VIK4', viking5: 'VIK5', viking6: 'VIK6', castor30: 'C30',
  apolloquad: 'R-4D', apollovernier: 'LMRCS', rutherford: 'RUTH', rutherfordvac: 'RVAC',
  hypercurie: 'HCUR', archimedes: 'ARCH', archimedesvac: 'AVAC', raptor: 'RAPT',
  raptorvac: 'R-VAC', superdraco: 'SDR', starlinkkrypton: 'SL-Kr', starlinkargon: 'SL-Ar',
  zefiro40: 'Z40', zefiro9: 'Z9', aeonvac: 'AE-V',
};

function shortLabel(value) {
  if (shortLabels[value]) return shortLabels[value];
  if (propellantSymbols.has(value)) return propellantSymbols.get(value);
  if (value.length <= 5) return value;
  const words = value.split(/\s+/);
  if (words.length === 1) return value.slice(0, 5).toUpperCase();
  return words.map(word => /^\d/.test(word) ? word : word[0]).join('').slice(0, 5).toUpperCase();
}

function tileButton(fullText) {
  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'tile-face';
  button.setAttribute('aria-label', fullText);
  return button;
}

const tileTip = document.querySelector('#tile-tip');
let tipTarget;
function hideTip() {
  tileTip.hidden = true;
  tipTarget = null;
}

function showTip(target) {
  tipTarget = target;
  tileTip.textContent = target.getAttribute('aria-label');
  tileTip.hidden = false;
  const box = target.getBoundingClientRect();
  const tip = tileTip.getBoundingClientRect();
  tileTip.style.left = Math.max(6, Math.min(innerWidth - tip.width - 6, box.left + (box.width - tip.width) / 2)) + 'px';
  tileTip.style.top = (box.top > tip.height + 8 ? box.top - tip.height - 6 : box.bottom + 6) + 'px';
}

for (const type of ['pointerover', 'focusin', 'click']) {
  rows.addEventListener(type, event => {
    const target = event.target.closest('.tile-face');
    if (target) showTip(target);
  });
}
rows.addEventListener('pointerleave', () => {
  if (document.activeElement !== tipTarget) hideTip();
});
rows.addEventListener('focusout', hideTip);
document.addEventListener('pointerdown', event => {
  if (!event.target.closest('.tile-face')) hideTip();
});
document.addEventListener('keydown', event => { if (event.key === 'Escape') hideTip(); });
window.addEventListener('scroll', hideTip, true);
window.addEventListener('resize', hideTip);

function clueValue(clue, format) {
  const value = document.createElement('span');
  value.className = 'clue-value';
  if (format === 'flags') {
    const countries = clue.value.split(' / ');
    if (countries.every(country => countryCodes.has(country))) {
      value.classList.add('country-flags');
      for (const country of countries) {
        const flag = document.createElement('img');
        flag.src = `/flags/${countryCodes.get(country)}`;
        flag.alt = country;
        value.append(flag);
      }
      return value;
    }
  }
  const vehicles = format === 'vehicles' ? clue.value.split(', ') : [];
  value.textContent = vehicles.length > 1
    ? shortLabel(vehicles[0]) + ' +' + (vehicles.length - 1)
    : shortLabel(clue.value);
  return value;
}

const winScreen = document.querySelector('#win-screen');
const helpScreen = document.querySelector('#help-screen');
const helpButton = document.querySelector('#open-help');
const helpSeenKey = 'aerospacle-help-seen';
const shareText = document.querySelector('#share-text');
const copyStatus = document.querySelector('#copy-status');

function openHelp() {
  helpScreen.showModal();
  try {
    localStorage.setItem(helpSeenKey, '1');
  } catch {
    // The dialog also works without persistent storage.
  }
}

helpButton.addEventListener('click', openHelp);
helpScreen.addEventListener('close', () => {
  if (!winScreen.open) helpButton.focus({ preventScroll: true });
});

document.querySelector('#close-result').addEventListener('click', () => winScreen.close());
winScreen.addEventListener('close', () => {
  if (input.disabled) document.querySelector('.board').focus();
});
document.querySelector('#copy-result').addEventListener('click', async () => {
  try {
    await navigator.clipboard.writeText(shareText.value);
    copyStatus.textContent = 'Result copied.';
  } catch {
    shareText.hidden = false;
    shareText.focus();
    shareText.select();
    copyStatus.textContent = 'Copy the selected result.';
  }
});

function showResult(game) {
  const answer = game.answer_row;
  const title = endless ? `Aerospacle Endless #${round.number}` : `Aerospacle #${puzzle.number}`;
  document.querySelector('#win-number').textContent = title;
  document.querySelector('#winning-engine').textContent = answer.name;
  winScreen.classList.toggle('lost', !game.won);
  document.querySelector('#win-score').textContent = game.won
    ? `Solved in ${game.rows.length} of ${puzzle.max_guesses} guesses`
    : `Out of guesses · ${game.rows.length} of ${puzzle.max_guesses} used`;

  const photo = document.querySelector('#win-photo');
  photo.hidden = !game.result_image?.url;
  if (!photo.hidden) {
    const image = photo.querySelector('img');
    image.src = game.result_image.url;
    image.alt = game.result_image.vehicle ? `Vehicle associated with ${answer.name}` : answer.name;
  }

  const facts = document.querySelector('#win-facts');
  facts.replaceChildren();
  answer.clues.forEach((clue, index) => {
    const label = document.createElement('dt');
    label.textContent = columns[index + 1].textContent;
    const value = document.createElement('dd');
    value.textContent = clue.value;
    facts.append(label, value);
  });

  const squares = { match: '🟩', miss: '⬛', higher: '🟨', lower: '🟨' };
  const grid = game.rows.map(row =>
    (row.id === answer.id ? squares.match : squares.miss) + row.clues.map(clue => squares[clue.result]).join('')
  );
  shareText.value = [title, ...grid, '', 'https://aerospacle.neelema.net', '#Aerospacle'].join('\n');
  copyStatus.textContent = '';
  shareText.hidden = true;
  if (helpScreen.open) helpScreen.close();
  winScreen.showModal();
}

function render(game, revealLatest = false) {
  if (endless) document.querySelector('#results-title').textContent = `Endless · Round ${round.number}`;
  hideTip();
  rows.replaceChildren();
  for (const row of game.rows) {
    const tr = rows.insertRow();
    if (revealLatest && row === game.rows.at(-1)) tr.classList.add('revealing');
    const name = document.createElement('th');
    name.scope = 'row';
    tr.append(name);
    name.className = 'engine';
    if (game.won && row === game.rows.at(-1)) name.classList.add('match');
    const engineTile = tileButton(row.name);
    engineTile.textContent = engineLabels[row.id] ?? shortLabel(row.id.toUpperCase());
    name.append(engineTile);
    for (const [index, clue] of row.clues.entries()) {
      const cell = tr.insertCell();
      cell.className = `clue ${clue.result}`;
      const marker = document.createElement('span');
      marker.className = 'clue-marker';
      marker.setAttribute('aria-hidden', 'true');
      marker.textContent = icons[clue.result];
      const heading = columns[index + 1];
      const contents = tileButton(`${heading.textContent} · ${clue.value} · ${clue.result}`);
      cell.dataset.label = heading.textContent;
      const format = heading.dataset.format;
      if (format === 'flags') cell.classList.add('country');
      contents.append(clueValue(clue, format));
      contents.append(marker);
      cell.append(contents);
      cell.setAttribute('aria-label', `${clue.value}, ${clue.result}`);
    }
  }

  const remaining = puzzle.max_guesses - game.rows.length;
  for (let index = 0; index < remaining; index++) {
    const slot = rows.insertRow();
    slot.className = 'unused';
    slot.setAttribute('aria-hidden', 'true');
    for (let column = 0; column < columns.length; column++) {
      const tile = slot.insertCell();
      if (column === 0) tile.textContent = String(game.rows.length + index + 1).padStart(2, '0');
    }
  }
  status.textContent = game.finished
    ? (game.won ? `Solved in ${game.rows.length}. ${game.answer}!` : 'Out of guesses')
    : `${remaining} ${remaining === 1 ? 'guess' : 'guesses'} remaining`;
  input.disabled = submit.disabled = game.finished;
  for (const button of nextRoundButtons) button.hidden = !(endless && game.finished);
  renderCards();
  if (game.finished) showResult(game);
}

for (const button of nextRoundButtons) {
  button.addEventListener('click', () => {
    if (button.hidden) return;
    if (winScreen.open) winScreen.close();
    const poolSize = round.pool_size ?? puzzle.original_pool_size;
    round = {
      ...round,
      number: round.number + 1,
      pool_size: round.number % poolSize === 0 ? puzzle.pool_size : poolSize,
    };
    history = [];
    saveProgress();
    render({ rows: [], finished: false, won: false });
    input.focus();
  });
}

function closeSuggestions() {
  searchVersion++;
  suggestions.hidden = true;
  suggestions.replaceChildren();
}

function selectEngine(engine) {
  selectedEngine = engine.id;
  input.value = engine.name;
  closeSuggestions();
}

function card(title, detail, photo) {
  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'picker-card';
  if (photo) {
    const image = document.createElement('img');
    image.className = 'vehicle-photo';
    image.src = photo;
    image.alt = '';
    image.loading = 'lazy';
    button.append(image);
  }
  const caption = document.createElement('span');
  caption.className = 'card-caption';
  const name = document.createElement('span');
  name.textContent = title;
  const description = document.createElement('span');
  description.className = 'card-detail';
  description.textContent = detail;
  caption.append(name, description);
  button.append(caption);
  return button;
}

function groupCard(group) {
  const count = group.engines.length;
  const countLabel = `${count} ${count === 1 ? 'engine' : 'engines'}`;
  const button = card(group.name, countLabel, group.photo);
  button.addEventListener('click', () => {
    selectedGroup = group;
    enginePage = 0;
    closeSuggestions();
    renderCards();
    pickerTitle.focus();
  });
  return button;
}

function engineCard(engine) {
  const alreadyGuessed = history.includes(engine.id);
  const detail = [
    engine.role,
    engine.context,
    engine.unflown ? 'Not flowned' : null,
    alreadyGuessed ? 'Already guessed' : null,
  ].filter(Boolean).join(' · ');
  const button = card(engine.name, detail, engine.photo ?? engine.vehiclePhoto ?? selectedGroup.photo);
  if (engine.photo) button.classList.add('engine-card');
  button.disabled = alreadyGuessed || input.disabled;
  button.addEventListener('click', () => {
    if (input.disabled) return;
    selectEngine(engine);
    submit.focus();
  });
  return button;
}

function renderCards() {
  const items = selectedGroup?.engines ?? browseMode.groups;
  const start = (selectedGroup ? enginePage : groupPage) * cardsPerPage;
  const end = Math.min(start + cardsPerPage, items.length);
  pickerTitle.textContent = selectedGroup?.name ?? 'Browse engines';
  allGroups.hidden = !selectedGroup;
  allGroups.textContent = browseMode.back;
  pickerCards.replaceChildren(...items.slice(start, end).map(selectedGroup ? engineCard : groupCard));
  pickerRange.textContent = items.length > cardsPerPage ? `${start + 1}–${end} of ${items.length}` : '';
  previousCards.disabled = start === 0;
  nextCards.disabled = end === items.length;
}

function turnPage(direction) {
  if (selectedGroup) enginePage += direction;
  else groupPage += direction;
  renderCards();
  if (document.activeElement === previousCards && previousCards.disabled) nextCards.focus();
  else if (document.activeElement === nextCards && nextCards.disabled) previousCards.focus();
}

previousCards.addEventListener('click', () => turnPage(-1));
nextCards.addEventListener('click', () => turnPage(1));
allGroups.addEventListener('click', () => {
  const selectedIndex = browseMode.groups.indexOf(selectedGroup) % cardsPerPage;
  selectedGroup = undefined;
  renderCards();
  pickerCards.children[selectedIndex]?.focus();
});

document.querySelector('.browse-modes').addEventListener('change', event => {
  browseMode = browseModes[event.target.value];
  groupPage = 0;
  enginePage = 0;
  selectedGroup = undefined;
  closeSuggestions();
  renderCards();
});

function groupByField(engines, field) {
  const groups = new Map();
  for (const engine of engines) {
    for (const value of engine[field].split(' / ')) {
      const name = value[0].toUpperCase() + value.slice(1);
      if (!groups.has(name)) groups.set(name, { name, engines: [] });
      groups.get(name).engines.push(engine);
    }
  }
  for (const group of groups.values()) {
    group.engines.sort((a, b) => a.name.localeCompare(b.name));
    if (field === 'role') {
      group.photo = `/stages/${group.name.toLowerCase()}`;
    } else {
      const cover = group.engines.find(engine => engine.photo) ?? group.engines[0];
      group.photo = cover.photo ?? cover.vehiclePhoto;
    }
  }
  return [...groups.values()].sort((a, b) => a.name.localeCompare(b.name));
}

async function loadVehicles() {
  try {
    const vehicles = await request('/api/vehicles');
    browseModes.vehicle.groups = vehicles;
    const engines = new Map();
    for (const vehicle of vehicles) {
      for (const engine of vehicle.engines) {
        if (engines.has(engine.id)) continue;
        engines.set(engine.id, {
          ...engine,
          context: null,
          vehiclePhoto: vehicle.photo,
        });
      }
    }
    browseModes.role.groups = groupByField(engines.values(), 'role');
    browseModes.maker.groups = groupByField(engines.values(), 'maker');
    pickerStatus.hidden = true;
    renderCards();
  } catch {
    pickerStatus.textContent = 'Could not load vehicles. Reload to try again.';
  }
}

input.addEventListener('input', async () => {
  selectedEngine = undefined;
  closeSuggestions();
  const version = searchVersion;
  const query = input.value.trim();
  if (!query) return;

  try {
    const matches = await request(`/api/search?q=${encodeURIComponent(query)}`);
    if (version !== searchVersion) return;
    for (const match of matches) {
      const item = document.createElement('li');
      const button = document.createElement('button');
      const kind = document.createElement('small');
      button.type = 'button';
      const label = document.createElement('span');
      label.textContent = match.name;
      if (match.alias) {
        const alias = document.createElement('span');
        alias.className = 'alias';
        alias.textContent = ` (${match.alias})`;
        label.append(alias);
      }
      kind.textContent = [
        match.role,
        match.unflown ? 'Not flowned' : null,
      ].filter(Boolean).join(' · ');
      if (match.photo) {
        const image = document.createElement('img');
        image.className = 'search-photo';
        image.src = match.photo;
        image.alt = '';
        image.loading = 'lazy';
        label.prepend(image);
      }
      button.append(label, kind);
      button.addEventListener('click', () => {
        selectEngine(match);
        input.focus();
      });
      item.append(button);
      suggestions.append(item);
    }
    suggestions.hidden = !matches.length;
  } catch {
    // An alias can still be submitted directly if suggestions fail to load.
  }
});

form.addEventListener('keydown', (event) => {
  if (event.key === 'Escape') {
    if (suggestions.contains(document.activeElement)) input.focus();
    closeSuggestions();
  } else if (event.key === 'ArrowDown' && !suggestions.hidden) {
    event.preventDefault();
    const buttons = [...suggestions.querySelectorAll('button')];
    buttons[(buttons.indexOf(document.activeElement) + 1) % buttons.length].focus();
  } else if (event.key === 'ArrowUp' && suggestions.contains(document.activeElement)) {
    event.preventDefault();
    const buttons = [...suggestions.querySelectorAll('button')];
    (buttons[buttons.indexOf(document.activeElement) - 1] ?? input).focus();
  }
});

document.addEventListener('pointerdown', (event) => {
  if (!form.contains(event.target)) closeSuggestions();
});

form.addEventListener('submit', async (event) => {
  event.preventDefault();
  const guess = selectedEngine ?? input.value.trim();
  if (input.disabled || !guess) return;
  input.disabled = submit.disabled = true;
  closeSuggestions();
  try {
    const game = await play([...history, guess]);
    history = game.rows.map(row => row.id);
    saveProgress();
    input.value = '';
    selectedEngine = undefined;
    render(game, true);
  } catch (error) {
    input.disabled = submit.disabled = false;
    status.textContent = error.message;
  }
  if (!input.disabled) input.focus();
});

function saveProgress() {
  try {
    localStorage.setItem(storageKey, JSON.stringify(endless ? { round, history } : history));
  } catch {
    // Play remains available when browser storage is blocked.
  }
}

function startDailyCountdown() {
  const counters = document.querySelectorAll('.reset-countdown');
  const deadline = Date.now() + (puzzle.resets_at_ms - puzzle.server_time_ms);
  function tick() {
    const seconds = Math.ceil((deadline - Date.now()) / 1000);
    if (seconds <= 0) {
      location.reload();
      return;
    }
    const parts = [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60, seconds % 60];
    const clock = parts.map(part => String(part).padStart(2, '0')).join(':');
    for (const counter of counters) {
      counter.textContent = `Next puzzle in ${clock}`;
      counter.hidden = false;
    }
  }
  tick();
  setInterval(tick, 1000);
  document.addEventListener('visibilitychange', () => {
    if (!document.hidden) tick();
  });
}

async function start() {
  document.querySelector(endless ? '#endless-mode' : '#daily-mode').setAttribute('aria-current', 'page');
  if (endless) {
    document.title = 'Aerospacle · Endless';
    date.hidden = true;
    document.querySelector('#results-title').textContent = 'Endless';
    status.textContent = 'Loading puzzle…';
  }
  try {
    puzzle = await request('/api/puzzle', { cache: 'no-store' });
    if (!endless) startDailyCountdown();
    const today = new Date(puzzle.day * 86_400_000);
    date.dateTime = today.toISOString().slice(0, 10);
    date.textContent = today.toLocaleDateString(undefined, {
      month: 'short', day: 'numeric', year: 'numeric', timeZone: 'UTC',
    });
    storageKey = endless ? 'aerospacle-endless' : `aerospacle-rocket-expanded-${puzzle.day}`;
    let saved;
    try {
      saved = JSON.parse(localStorage.getItem(storageKey));
    } catch {
      // Start with a fresh board if storage is unavailable.
    }
    if (endless) {
      const validUint = n => Number.isInteger(n) && n >= 0 && n <= 0xffffffff;
      if (validUint(saved?.round?.seed) && validUint(saved.round.number) && saved.round.number > 0) {
        round = saved.round;
        saved = saved.history;
      } else {
        round = { seed: crypto.getRandomValues(new Uint32Array(1))[0], number: 1, pool_size: puzzle.pool_size };
        saved = [];
        saveProgress();
      }
    }
    if (Array.isArray(saved) && saved.every(id => typeof id === 'string')) {
      history = saved.slice(0, puzzle.max_guesses);
    }
    if (history.length) {
      try {
        render(await play(history));
        return;
      } catch {
        history = [];
      }
    }
    render(await play(history));
    try {
      if (!localStorage.getItem(helpSeenKey) && !helpScreen.open) openHelp();
    } catch {
      // Players can still open help from the header if storage is blocked.
    }
  } catch {
    status.textContent = 'Could not load the puzzle. Reload to try again.';
  }
}

loadVehicles();
start();
