import sys
from datetime import datetime
from pathlib import Path
from urllib.parse import unquote


log = Path(sys.argv[1] if len(sys.argv) > 1 else "dist/http-access.log")
requests = []

for line in log.read_text(encoding="utf-8").splitlines():
    timestamp = line.split("[", 1)[1].split("]", 1)[0]
    target = line.split('"GET ', 1)[1].split(" HTTP/", 1)[0]
    requests.append((datetime.strptime(timestamp, "%d/%b/%Y:%H:%M:%S.%f %z"), target))

characters = {}
for index in range(len(requests) - 1):
    start, target = requests[index]
    next_start = requests[index + 1][0]
    if not target.startswith("/api/recherche?q="):
        continue
    if (next_start - start).total_seconds() < 1:
        continue

    sql = unquote(target.split("?q=", 1)[1])
    position = int(sql.split("LIMIT 1),", 1)[1].split(",", 1)[0])
    candidate = sql.split(")='", 1)[1].split("'", 1)[0]
    characters[position] = candidate

print("".join(characters[position] for position in sorted(characters)))
