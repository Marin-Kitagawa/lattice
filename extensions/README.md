# Lattice browser extensions

Save the page you are reading to a Lattice **reading list** or **journey**, without leaving the
browser. The extension talks to Lattice over a localhost bridge; it never sends the page anywhere
else.

```
extensions/
├── chrome/    Manifest V3, load unpacked in Chrome / Edge / Brave
└── firefox/   Manifest V2, temporary load in Firefox
```

## 1. Start Lattice

Open Lattice and go to **Reading**. At the bottom of the page you will see:

```
LOCAL BRIDGE · 127.0.0.1:47822
[token…]  COPY TOKEN
```

Click **COPY TOKEN**. Lattice must stay running while you save pages.

## 2. Load the extension

### Chrome, Edge, Brave

1. Open `chrome://extensions` (or `edge://extensions`, `brave://extensions`).
2. Turn on **Developer mode**.
3. Choose **Load unpacked** and select `extensions/chrome`.
4. Pin **Lattice · save a page** to the toolbar.

### Firefox

1. Open `about:debugging#/runtime/this-firefox`.
2. Choose **Load Temporary Add-on…** and pick `extensions/firefox/manifest.json`.
3. Pin the extension if you like. A temporary add-on disappears when Firefox restarts; for a
   permanent install, sign the folder through addons.mozilla.org or use
   `web-ext run --source-dir extensions/firefox`.

## 3. Connect

Click the Lattice icon in the toolbar. Open **Bridge settings** and paste the token; the bridge URL
is already `http://127.0.0.1:47822`. Press **Save settings**.

The popup shows the current page, a Reading/Journey switch, the existing lists or journeys, an
optional note, and **Save to Lattice**. Choosing **＋ New reading list…** or **＋ New journey…**
creates it from the popup before saving the page.

## What it writes

- Reading: title, URL, note, chosen list, created time.
- Journey: title, URL, note, today's date, chosen journey.
- New lists and journeys are created in the same SQLite database as the app.

The extension only calls `http://127.0.0.1:47822`. The token is stored in the browser's extension
storage; Lattice stores the same token in `settings.bridge_token` in its local database. To revoke
it, delete that setting (or change it) in the database and paste the new token into the extension;
old tokens stop working immediately.

## CORS and ports

The bridge binds only to `127.0.0.1:47822`, answers `OPTIONS` preflights, and accepts
`X-Lattice-Token`. If port 47822 is taken, Lattice shows the bridge as unavailable; stop the other
process and restart Lattice.

## Icons

The toolbar icons are generated from `assets/brand/logo_lattice.png` at 16, 32, 48, 96/128 px.
