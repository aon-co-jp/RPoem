"""Check loopback static content without credentials, redirects or proxies."""
import datetime
import http.client
import json
import re
import sys
import time
from pathlib import Path


def fetch(port, path, mime="text/html"):
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=3)
    try:
        conn.request("GET", path)
        response = conn.getresponse()
        if response.status != 200 or response.headers.get_content_type() not in mime.split():
            raise ValueError(f"{path}: HTTP {response.status} or unexpected MIME")
        body = response.read(2097153)
        if not body.strip() or len(body) > 2097152 or response.length:
            raise ValueError(f"{path}: empty, oversized or truncated")
        return body.decode("utf-8-sig")
    finally:
        conn.close()


def check(config, today, full=False):
    port = config["port"]
    home = fetch(port, "/")
    if config["title"] not in home:
        raise ValueError("unexpected home page")
    if "catalog" in config:
        name = config["catalog"]
        docs = config["docs_port"]
        page = fetch(docs, f"/docs/{name}-catalog.html")
        links = re.findall(r'href="(' + re.escape(name) + r'-doc-[a-f0-9]{20}\.html)"', page)
        if not links or f"<title>{name} " not in page:
            raise ValueError("invalid or empty catalog")
        # Rotate through articles, including rarely visited translations.
        index = int(time.time() // 900) % len(links)
        for link in dict.fromkeys(links if full else [links[index]]):
            article = fetch(docs, "/docs/" + link)
            if f"<title>{name} " not in article or "</main>" not in article:
                raise ValueError("unexpected document " + link)
        return f"{len(set(links))} documents" if full else links[index]
    assets = set(re.findall(r'(?:src|href)="(?:/open-calendar/)?([\w.-]+\.(?:js|css))"', home))
    if not set(config["required"]).issubset(assets):
        raise ValueError("missing calendar asset references")
    for asset in sorted(assets):
        mime = "text/css" if asset.endswith(".css") else "text/javascript application/javascript"
        body = fetch(port, "/" + asset, mime)
        if asset == "holidays.js":
            year = today.year + (today.month >= config["next_year_from"])
            dates = set(re.findall(fr'"{year}-(\d\d-\d\d)"\s*:', body))
            if len(dates) < 16 or not {"01-01", "11-23"} <= dates:
                raise ValueError(f"check holiday coverage for {year}")
    return f"{len(assets)} assets"


def run(config, full=False):
    for attempt in range(3):
        try:
            jst = datetime.timezone(datetime.timedelta(hours=9))
            return check(config, datetime.datetime.now(jst).date(), full)
        except (OSError, ValueError, http.client.HTTPException):
            if attempt == 2:
                raise
            time.sleep(2)


if __name__ == "__main__":
    print(run(json.loads(Path(sys.argv[1]).read_text(encoding="utf-8")), "--all" in sys.argv[2:]))
