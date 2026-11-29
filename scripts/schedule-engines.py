"""Schedule appended catalog rows for a future Pacific midnight."""

from datetime import datetime, timedelta
from pathlib import Path
from zoneinfo import ZoneInfo


data = Path(__file__).resolve().parents[1] / "data"
catalog = (data / "engines.tsv").read_text().splitlines()
count = sum(1 for row in catalog if row and not row.startswith("#"))
schedule = data / "daily-pools.tsv"
lines = schedule.read_text().splitlines()
last_date, last_count = lines[-1].split("|")

if count < int(last_count):
    raise SystemExit("Scheduled catalog rows are missing. Restore them before scheduling additions.")
if count == int(last_count):
    print("All engines are already scheduled.")
else:
    tomorrow = datetime.now(ZoneInfo("America/Los_Angeles")).date() + timedelta(days=1)
    effective = max(tomorrow.isoformat(), last_date)
    entry = f"{effective}|{count}"
    if effective == last_date:
        lines[-1] = entry
    else:
        lines.append(entry)
    schedule.write_text("\n".join(lines) + "\n")
    print(f"Scheduled {count - int(last_count)} new engines for Daily on {effective} at midnight PT.")
