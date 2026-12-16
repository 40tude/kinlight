// The page: shows the screens and asks the engine for everything that touches the vault.
// Every visible text comes from the strings file, through text() or a data-text attribute.
"use strict";

const $ = (id) => document.getElementById(id);

// ---------- texts ----------

const STRINGS = JSON.parse($("kinlight-strings").textContent);

/** Returns the text of a key, with its {placeholders} filled. */
function text(key, values = {}) {
  return STRINGS[key].replace(/\{(\w+)\}/g, (_, name) => values[name]);
}

for (const node of document.querySelectorAll("[data-text]")) node.textContent = text(node.dataset.text);

/** Text shown for each error code of the engine. Any other failure is unexpected. */
const UNLOCK_ERRORS = {
  wrong_passphrase: "unlock.wrong_passphrase",
  invalid_vault: "unlock.invalid_vault",
  unsupported_format: "unlock.unsupported_format",
};

// ---------- engine ----------

/** Starts the engine in a worker, or in the page when the browser refuses workers. */
async function loadEngine() {
  const code = $("kinlight-engine").textContent;
  const wasm = Uint8Array.from(atob($("kinlight-wasm").textContent), (c) => c.charCodeAt(0));
  try {
    return await startWorker(code, wasm);
  } catch {
    const script = document.createElement("script");
    script.textContent = code;
    document.head.append(script);
    const engine = startEngine(wasm);
    return async (operation, argument) => {
      // Lets the browser draw the waiting message before the page freezes.
      await new Promise((resolve) => setTimeout(resolve, 50));
      return engine[operation](argument);
    };
  }
}

function startWorker(code, wasm) {
  return new Promise((resolve, reject) => {
    const url = URL.createObjectURL(new Blob([code], { type: "text/javascript" }));
    const worker = new Worker(url);
    const pending = new Map();
    let lastId = 0;
    const call = (operation, argument) => new Promise((done, fail) => {
      pending.set(++lastId, { done, fail });
      worker.postMessage({ id: lastId, operation, argument });
    });
    worker.onerror = () => {
      reject(new Error("worker"));
      for (const { fail } of pending.values()) fail(new Error("worker"));
      pending.clear();
    };
    worker.onmessage = ({ data }) => {
      if (data.ready) return resolve(call);
      if (data.id === undefined) return reject(new Error(data.error));
      const { done, fail } = pending.get(data.id);
      pending.delete(data.id);
      if (data.error === undefined) done(data.result);
      else fail(new Error(data.error));
    };
    worker.postMessage({ wasm });
  });
}

const engine = loadEngine();
engine.catch(() => {}); // Reported when the person tries to open the vault.

// ---------- lock screen ----------

const VAULT_JSON = $("kinlight-vault").textContent;

function showLockScreen() {
  $("vault-screen").hidden = true;
  $("vault-screen").replaceChildren();
  $("passphrase").value = "";
  setPassphraseVisible(false);
  setStatus("");
  $("lock-screen").hidden = false;
  $("passphrase").focus();
}

function setPassphraseVisible(visible) {
  $("show-passphrase").checked = visible;
  $("passphrase").type = visible ? "text" : "password";
}

function setStatus(message, isError = false) {
  $("unlock-status").textContent = message;
  $("unlock-status").className = isError ? "error" : "muted";
}

async function unlock(event) {
  event.preventDefault();
  const controls = [$("passphrase"), $("show-passphrase"), $("unlock-button")];
  for (const control of controls) control.disabled = true;
  setStatus(text("unlock.wait"));
  let view, failure;
  try {
    const call = await engine;
    view = await call("unlock", { json: VAULT_JSON, passphrase: $("passphrase").value });
  } catch (error) {
    failure = error;
  }
  for (const control of controls) control.disabled = false;
  if (failure) {
    const known = Object.hasOwn(UNLOCK_ERRORS, failure.message);
    setStatus(text(known ? UNLOCK_ERRORS[failure.message] : "unlock.unexpected"), true);
    $("passphrase").select();
  } else {
    $("passphrase").value = "";
    $("lock-screen").hidden = true;
    showVault(view);
  }
}

// ---------- vault screen ----------

/** Creates an element. Children are nodes or plain text, never HTML. */
function el(tag, properties, ...children) {
  const node = Object.assign(document.createElement(tag), properties);
  node.append(...children);
  return node;
}

function showVault(view) {
  const lock = el("button", { type: "button", className: "secondary" }, text("vault.lock"));
  lock.addEventListener("click", showLockScreen);
  const title = el("h1", { tabIndex: -1 }, text("vault.opened_as", { name: view.name }));
  const parts = [el("div", { className: "card top" }, title, lock)];
  if (view.damagedCount > 0) {
    const message = text("vault.damaged", { count: view.damagedCount });
    parts.push(el("p", { className: "card error", role: "alert" }, message));
  }
  if (view.fiches.length > 0) {
    parts.push(el("h2", {}, text("entry.list")), ...view.fiches.map(ficheCard));
  } else if (view.damagedCount === 0) {
    parts.push(el("p", { className: "card" }, text("vault.empty")));
  }
  parts.push(el("p", { className: "muted" }, versionText()));
  $("vault-screen").replaceChildren(...parts);
  $("vault-screen").hidden = false;
  title.focus();
}

function ficheCard(fiche) {
  const card = el("details", { className: "card" }, el("summary", {}, fiche.title));
  const add = (key, value, content) => {
    if (value.trim()) card.append(el("h3", {}, text(key)), content(value));
  };
  const plain = (value) => el("p", { className: "value" }, value);
  add("entry.url", fiche.url, plain);
  add("entry.login", fiche.login, plain);
  add("entry.password", fiche.password, passwordField);
  add("entry.procedure", fiche.procedure, stepList);
  add("entry.notes", fiche.notes, plain);
  return card;
}

function passwordField(password) {
  const MASK = "•".repeat(8); // Always the same length, to say nothing about the password.
  const value = el("span", { className: "value secret" }, MASK);
  const button = el("button", { type: "button", className: "secondary" }, text("entry.show_password"));
  let shown = false;
  button.addEventListener("click", () => {
    shown = !shown;
    value.textContent = shown ? password : MASK;
    button.textContent = shown ? text("entry.hide_password") : text("entry.show_password");
  });
  return el("div", { className: "password" }, value, button);
}

function stepList(procedure) {
  const steps = procedure.split("\n").filter((step) => step.trim());
  return el("ol", {}, ...steps.map((step) => el("li", {}, step)));
}

/** The version is readable without a passphrase. A damaged vault may have none. */
function versionText() {
  try {
    const { version } = JSON.parse(VAULT_JSON);
    return /^\d{8}_\d{6}$/.test(version) ? text("vault.version", { version }) : "";
  } catch {
    return "";
  }
}

// ---------- start ----------

$("show-passphrase").addEventListener("change", (event) => setPassphraseVisible(event.target.checked));
$("unlock-form").addEventListener("submit", unlock);
$("file-version").textContent = versionText();
showLockScreen();
