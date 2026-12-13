const DEFAULTS = { base: "http://127.0.0.1:47822", token: "" };

let settings = { ...DEFAULTS };
let tab = { title: "", url: "" };
let mode = "reading";
let lists = [];
let journeys = [];

const $ = (id) => document.getElementById(id);

function storageGet(defaults) {
  return new Promise((resolve) => {
    chrome.storage.local.get(defaults, (value) => resolve(value || defaults));
  });
}

function storageSet(value) {
  return new Promise((resolve) => chrome.storage.local.set(value, resolve));
}

function activeTab() {
  return new Promise((resolve) => {
    chrome.tabs.query({ active: true, currentWindow: true }, (tabs) => {
      resolve((tabs && tabs[0]) || { title: "", url: "" });
    });
  });
}

async function api(path, options = {}) {
  const headers = { "Content-Type": "application/json", "X-Lattice-Token": settings.token };
  const response = await fetch(settings.base.replace(/\/$/, "") + path, {
    ...options,
    headers: { ...headers, ...(options.headers || {}) },
  });
  let data;
  try {
    data = await response.json();
  } catch (_) {
    throw new Error(`Lattice returned ${response.status}`);
  }
  if (!response.ok || data.ok === false) {
    throw new Error(data.error || `Lattice returned ${response.status}`);
  }
  return data;
}

function setStatus(message, kind = "") {
  const status = $("status");
  status.textContent = message;
  status.className = kind;
}

function showSettings(open) {
  $("settingsBox").open = open;
}

function fillTargets() {
  const select = $("target");
  const items = mode === "reading" ? lists : journeys;
  select.innerHTML = "";
  for (const item of items) {
    const option = document.createElement("option");
    option.value = String(item.id);
    option.textContent = item.name;
    select.appendChild(option);
  }
  const fresh = document.createElement("option");
  fresh.value = "new";
  fresh.textContent = mode === "reading" ? "＋ New reading list…" : "＋ New journey…";
  select.appendChild(fresh);
  $("newName").hidden = select.value !== "new";
  $("targetLabel").textContent = mode === "reading" ? "Reading list" : "Journey";
}

async function loadState() {
  try {
    const state = await api("/state", { method: "GET" });
    lists = state.lists || [];
    journeys = state.journeys || [];
    setStatus(`Connected · v${state.version || ""}`, "ok");
    showSettings(false);
    fillTargets();
  } catch (error) {
    setStatus(error.message, "error");
    if (/token|401/i.test(error.message)) showSettings(true);
  }
}

async function save() {
  const button = $("save");
  button.disabled = true;
  try {
    let id = $("target").value;
    const name = $("newName").value.trim();
    if (id === "new") {
      if (!name) throw new Error(mode === "reading" ? "Name the reading list" : "Name the journey");
      const created = await api(mode === "reading" ? "/list" : "/journey", {
        method: "POST",
        body: JSON.stringify({ name }),
      });
      id = String(created.id);
      await loadState();
      $("target").value = id;
    }
    if (!id) throw new Error(mode === "reading" ? "Choose a reading list" : "Choose a journey");
    const today = new Date();
    const localDay = [
      today.getFullYear(),
      String(today.getMonth() + 1).padStart(2, "0"),
      String(today.getDate()).padStart(2, "0"),
    ].join("-");
    const payload = {
      kind: mode,
      title: tab.title || tab.url || "Untitled page",
      url: tab.url || "",
      note: $("note").value,
      day: localDay,
    };
    if (mode === "reading") payload.list_id = Number(id);
    else payload.journey_id = Number(id);
    await api("/save", { method: "POST", body: JSON.stringify(payload) });
    const target = (mode === "reading" ? lists : journeys).find((item) => String(item.id) === String(id));
    setStatus(`Saved${target ? " to " + target.name : ""}`, "ok");
    $("note").value = "";
  } catch (error) {
    setStatus(error.message, "error");
    if (/token|401/i.test(error.message)) showSettings(true);
  } finally {
    button.disabled = false;
  }
}

function setMode(next) {
  mode = next;
  $("modeReading").classList.toggle("active", mode === "reading");
  $("modeJourney").classList.toggle("active", mode === "journey");
  fillTargets();
}

async function init() {
  settings = await storageGet(DEFAULTS);
  $("base").value = settings.base;
  $("token").value = settings.token;
  tab = await activeTab();
  $("pageTitle").textContent = tab.title || tab.url || "Current page";
  $("pageUrl").textContent = tab.url || "";
  $("modeReading").addEventListener("click", () => setMode("reading"));
  $("modeJourney").addEventListener("click", () => setMode("journey"));
  $("target").addEventListener("change", () => {
    $("newName").hidden = $("target").value !== "new";
  });
  $("save").addEventListener("click", save);
  $("saveSettings").addEventListener("click", async () => {
    settings = { base: $("base").value.trim() || DEFAULTS.base, token: $("token").value.trim() };
    await storageSet(settings);
    setStatus("Settings saved", "ok");
    await loadState();
  });
  if (!settings.token) {
    showSettings(true);
    setStatus("Paste the extension token from Lattice.", "error");
    return;
  }
  await loadState();
}

init();
