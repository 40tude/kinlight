// The page: shows the screens and asks the engine for everything that touches the vault.
// Every visible text comes from the strings file, through text() or a data-text attribute.
"use strict";

// Copy of the page as it was opened, to write the next file. Must stay the first statement: any
// change made to the page before this line would end up in every saved file.
const PRISTINE_PAGE = document.documentElement.cloneNode(true);

const $ = (id) => document.getElementById(id);

// Scripts run: the message for the opposite case goes away. Saved files keep it, see PRISTINE_PAGE.
$("no-script").remove();

// ---------- texts ----------

/** Every text, by language then by key. A language lacks the texts that are not translated yet. */
const LANGUAGES = JSON.parse($("kinlight-strings").textContent);
/** The language that has every text. */
const REFERENCE = "en-US";

/** The first language of the browser that the file holds: the same, or else another of its family. */
function browserLanguage() {
  const codes = Object.keys(LANGUAGES);
  const family = (code) => code.toLowerCase().split("-")[0];
  for (const wanted of navigator.languages) {
    const found = codes.find((code) => code.toLowerCase() === wanted.toLowerCase())
      ?? codes.find((code) => family(code) === family(wanted));
    if (found) return found;
  }
  return REFERENCE;
}

/** The language shown. Chosen for this visit only: a file does not remember it. */
let language = browserLanguage();

/**
 * Returns the text of a key, with its {placeholders} filled. A text that counts something has one
 * sentence per plural form, chosen by `values.count`. Numbers are written as the language does.
 */
function text(key, values = {}) {
  const used = Object.hasOwn(LANGUAGES[language], key) ? language : REFERENCE;
  let found = LANGUAGES[used][key];
  if (typeof found !== "string") found = found[new Intl.PluralRules(used).select(values.count)] ?? found.other;
  return found.replace(/\{(\w+)\}/g, (_, name) =>
    typeof values[name] === "number" ? values[name].toLocaleString(used) : values[name]);
}

/** Shows a text. Words between two pairs of asterisks, such as **secret**, are shown in bold. Never HTML. */
function setText(node, key) {
  const parts = text(key).split("**");
  node.replaceChildren(...parts.map((part, index) => (index % 2 ? el("strong", {}, part) : part)));
}

/** Writes, in the language shown, the texts that do not depend on what the person does. */
function applyLanguage() {
  document.documentElement.lang = language;
  document.title = text("app.title");
  $("language").setAttribute("aria-label", text("language.label"));
  for (const node of document.querySelectorAll("[data-text]")) setText(node, node.dataset.text);
  for (const node of document.querySelectorAll("[data-placeholder]")) node.placeholder = text(node.dataset.placeholder);
}
applyLanguage();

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
      else fail(Object.assign(new Error(data.error), { entryIds: data.entryIds, line: data.line }));
    };
    worker.postMessage({ wasm });
  });
}

const engine = loadEngine();
engine.catch(() => {}); // Reported when the person sends a form.

/** The engine sorts the lists, in the order of the language shown. */
const tellLanguage = () => engine.then((call) => call("setLanguage", language)).catch(() => {});
tellLanguage();

// ---------- limits ----------

/** Share of a limit from which the count of a field is shown. */
const COUNT_SHOWN_FROM = 0.9;

/** The limits of the engine on what can be written, by name. Undefined until it answers. */
let limits;
const limitsKnown = engine.then(async (call) => {
  limits = await call("limits");
});
limitsKnown.catch(() => {});

/** The length that the engine counts: characters, and for a name without the spaces around it. */
function lengthOf(input) {
  const name = input.dataset.limit === "firstName" || input.dataset.limit === "lastName";
  return [...(name ? input.value.trim().normalize("NFC") : input.value)].length;
}

/**
 * Shows the count under a field that gets close to its limit, named by `data-limit`. Nothing is ever
 * cut: no `maxlength`, which would drop the end of a pasted text without a word. Returns whether the
 * field holds too much.
 */
function showCount(input) {
  const max = limits?.[input.dataset.limit];
  if (!max) return false;
  const count = lengthOf(input);
  let note = input.nextElementSibling;
  if (!note?.classList.contains("count")) {
    note = el("p", { className: "count muted", id: `${input.id}-count` });
    input.after(note);
    const described = input.getAttribute("aria-describedby");
    input.setAttribute("aria-describedby", described ? `${described} ${note.id}` : note.id);
  }
  const over = count > max;
  note.hidden = count < max * COUNT_SHOWN_FROM;
  note.classList.toggle("error", over);
  note.classList.toggle("muted", !over);
  note.textContent = text(over ? "limit.over" : "limit.count", { count, max });
  input.setAttribute("aria-invalid", String(over));
  return over;
}

/** Shows the counts of the limited fields of `area`, and returns the first one that holds too much. */
const tooLongIn = (area) => [...area.querySelectorAll("[data-limit]")].filter(showCount)[0];

/** Tells why `area` cannot be sent, on its status line. Returns whether it cannot. */
function refusedForLength(area, status) {
  const field = tooLongIn(area);
  if (!field) return false;
  status.textContent = text("limit.refused");
  status.classList.add("error");
  status.classList.remove("muted");
  field.focus();
  return true;
}

document.addEventListener("input", ({ target }) => {
  if (target.dataset.limit) showCount(target);
});

/** Sends a request to the engine. The controls of `area` are disabled meanwhile, to send it only once. */
async function askEngine(area, operation, argument) {
  const controls = [...area.querySelectorAll("button, input, textarea")];
  for (const control of controls) control.disabled = true;
  try {
    const call = await engine;
    return await call(operation, argument);
  } finally {
    for (const control of controls) control.disabled = false;
  }
}

// ---------- forms ----------

function setStatus(id, message, isError = false) {
  $(id).textContent = message;
  $(id).classList.toggle("error", isError);
  $(id).classList.toggle("muted", !isError);
}

/** Removes the message that asks for required fields as soon as they all hold something. */
function clearOnceNamed(status, key, ...fields) {
  for (const field of fields) {
    field.addEventListener("input", () => {
      if (status.textContent === text(key) && fields.every(({ value }) => value.trim())) status.textContent = "";
    });
  }
}

/** A mouse or a touchpad: focusing a field does not open a keyboard over the page. */
const onComputer = () => matchMedia("(pointer: fine)").matches;

/** On a phone, the hint of the passphrase field would be cut off: it goes under the field, on two lines. */
function showHint(hint) {
  $("passphrase").placeholder = onComputer() ? hint : "";
  $("passphrase-hint").textContent = onComputer() ? "" : hint;
}

/** Shows or hides what is typed in a passphrase field, which has a "show-" checkbox. */
function setPassphraseVisible(id, visible) {
  $(`show-${id}`).checked = visible;
  $(id).type = visible ? "text" : "password";
}

function resetPassphrase(id) {
  $(id).value = "";
  setPassphraseVisible(id, false);
}

// ---------- vault file ----------

/**
 * The encrypted vault that the lock screen opens: the one of this file, then the last one saved from
 * this page. Without this, "Save, Lock, Open" in the same page would show the old content, and the
 * next save would write it again as the newest file: the changes would be lost. A reloaded page
 * starts again from its own file, which never changes.
 */
// A missing or empty block is a damaged vault, never an invitation to create one.
let vaultJson = $("kinlight-vault")?.textContent ?? "";

/** Only the build writes null, in a page where no vault was created yet. */
const HAS_NO_VAULT = vaultJson.trim() === "null";

/** The owner of the vault of the lock screen, or "" when this file does not say. Follows `vaultJson`. */
let vaultOwner = readOwner();

function readOwner() {
  try {
    const owner = JSON.parse($("kinlight-owner")?.textContent ?? "null");
    return typeof owner === "string" ? owner : "";
  } catch {
    return "";
  }
}

/** Returns the current UTC time, written as a vault version, YYYYMMDD_HHMMSS. */
function currentTime() {
  return new Date().toISOString().slice(0, 19).replace(/[-:]/g, "").replace("T", "_");
}

/**
 * Returns the name of a vault file, such as kinlight_vault_Bob_RAZOWSKI_20261216_112543.html.
 * `owner` is the full name given by the engine. Git ignores kinlight_vault_*, to keep real vaults
 * out of the public repository: change both together.
 */
function vaultFileName(owner, version) {
  // Accents, spaces and signs do not survive every mail program, USB stick or operating system.
  const plain = owner.normalize("NFD").replace(/[\u0300-\u036f]/g, "").normalize("NFC");
  const safe = plain.replace(/[^\p{L}\p{M}\p{N}-]+/gu, "_");
  // File systems refuse names above 255 bytes, and a letter takes up to 4.
  const short = [...safe].slice(0, 50).join("").replace(/^_+|_+$/g, "");
  return ["kinlight_vault", short, version].filter(Boolean).join("_") + ".html";
}

/** Returns the file name of this page, or "" when the browser hides it, as some phones do. */
function pageFileName() {
  try {
    const name = decodeURIComponent(location.pathname).split("/").pop();
    return /\.html?$/i.test(name) ? name : "";
  } catch {
    return "";
  }
}

/** Builds the file of a vault: this page, with another vault inside. */
function vaultFile(json, owner, version) {
  const page = PRISTINE_PAGE.cloneNode(true);
  // The engine never writes "<" in this block, so it cannot close its element.
  page.querySelector("#kinlight-vault").textContent = `\n${json}\n`;
  // A name must not close this element: "<" is escaped.
  page.querySelector("#kinlight-owner").textContent = JSON.stringify(owner).replace(/</g, "\\u003c");
  return { name: vaultFileName(owner, version), html: `<!DOCTYPE html>\n${page.outerHTML}\n` };
}

function download({ name, html }) {
  const url = URL.createObjectURL(new Blob([html], { type: "text/html" }));
  const link = el("a", { href: url, download: name });
  document.body.append(link);
  link.click();
  link.remove();
  // The browser may still be reading the file just after the click.
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

// ---------- update of an older file ----------

/** The file chosen for an update, `{ fileName }`, until its vault is saved in this page. */
let update;
/** The last file saved by a page that updated a vault: the next save replaces it, not this page. */
let updatedFile;

/**
 * Larger files are refused without being read. Far above a real vault: 999 beneficiaries who see
 * hundreds of entries stay under 50 MiB.
 */
const MAX_FILE_BYTES = 100 * 1024 * 1024;

/**
 * Reads the few things that an update takes from an older file. The document made by DOMParser is
 * inert: no script runs and nothing is loaded. Only text leaves it, and it never enters this page.
 */
async function readOldFile(file) {
  if (file.size > MAX_FILE_BYTES) throw new Error("too_large");
  const old = new DOMParser().parseFromString(await file.text(), "text/html");
  let owner;
  try {
    owner = JSON.parse(old.getElementById("kinlight-owner")?.textContent ?? "null");
  } catch {
    // Shown only: the name is written again from the vault at the next save.
  }
  return {
    json: old.getElementById("kinlight-vault")?.textContent ?? "",
    owner: typeof owner === "string" ? owner : "",
    program: old.getElementById("about")?.dataset.version ?? "",
  };
}

/** Splits a program version such as 0.1.0-alpha.9, or returns undefined for anything else. */
function parseProgram(version) {
  const found = /^(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?$/.exec(version);
  if (!found) return undefined;
  return { numbers: found.slice(1, 4).map(Number), suffix: found[4]?.split(".") ?? [] };
}

/**
 * Tells whether program version `a` comes after `b`, as in Semantic Versioning. A file without a
 * readable version was saved before alpha.8: it is not newer.
 */
function isNewerProgram(a, b) {
  const [left, right] = [parseProgram(a), parseProgram(b)];
  if (!left || !right) return false;
  for (let i = 0; i < 3; i++) {
    if (left.numbers[i] !== right.numbers[i]) return left.numbers[i] > right.numbers[i];
  }
  // A release comes after its alphas and betas.
  if (!left.suffix.length || !right.suffix.length) return right.suffix.length > left.suffix.length;
  const { compare } = new Intl.Collator("en-US", { numeric: true });
  for (let i = 0; i < Math.min(left.suffix.length, right.suffix.length); i++) {
    const order = compare(left.suffix[i], right.suffix[i]);
    if (order) return order > 0;
  }
  return left.suffix.length > right.suffix.length;
}

/** Says why nothing can be updated, in paragraphs. Nothing of the file stays. */
function showUpdateRefusal(...paragraphs) {
  update = undefined;
  lock();
  for (const id of ["lock-screen", "setup-screen"]) $(id).hidden = true;
  hideAbout();
  $("update-message").replaceChildren(...paragraphs.map((paragraph) => el("p", {}, paragraph)));
  $("update-screen").hidden = false;
  $("update-message").focus();
}

async function chooseOldFile({ target }) {
  const file = target.files[0];
  target.value = ""; // Choosing the same file again must work.
  if (!file) return;
  let old;
  let found;
  try {
    old = await readOldFile(file);
    const mine = $("about").dataset.version;
    const newer = isNewerProgram(old.program, mine);
    // A newer page may write what this one cannot read: its version is compared first.
    if (!newer) found = await (await engine)("inspect", old.json);
    if (newer || found.isNewer) {
      const versions = parseProgram(old.program)
        ? [text("update.older_vault", { version: old.program }), text("update.older_page", { version: mine })]
        : [];
      showUpdateRefusal(text("update.older"), ...versions, text("update.older_next"));
      return;
    }
  } catch {
    showUpdateRefusal(text("update.unreadable"));
    return;
  }
  update = { fileName: file.name };
  vaultJson = old.json;
  vaultOwner = old.owner;
  lock();
}

// ---------- setup screen: the owner creates a vault, or a guest gets an invitation code ----------

/**
 * Texts of the steps that both share, marked data-flow in the page. "prove" is a guest who comes back:
 * the owner calls and they need the control words, or they want to see their invitation code again.
 */
const FLOWS = {
  create: {
    title: "vault.create", passphraseIntro: "create.passphrase_intro", warning: "create.warning",
    checkWarning: "create.warning", checkTitle: "create.check_title", checkIntro: "create.check_intro", submit: "vault.create", leave: "invite.back",
  },
  invite: {
    title: "invite.title", passphraseIntro: "invite.passphrase_intro", warning: "invite.warning",
    checkWarning: "invite.check_warning", checkTitle: "create.check_title", checkIntro: "invite.check_intro", submit: "invite.submit", leave: "invite.back",
  },
  prove: {
    title: "invite.prove_title", passphraseIntro: "invite.passphrase_intro", warning: "invite.warning",
    checkWarning: "invite.prove_warning", checkTitle: "invite.prove_title", checkIntro: "invite.prove_intro",
    submit: "invite.prove_submit", leave: "invite.back_short",
  },
};
let flow;

function setFlow(name) {
  flow = name;
  for (const node of document.querySelectorAll("[data-flow]")) node.textContent = text(FLOWS[flow][node.dataset.flow]);
  for (const id of ["owner-name", "change-name"]) $(id).hidden = flow !== "create";
  $("leave-passphrase").hidden = flow === "create";
  // A guest who comes back typed a passphrase that this page did not draw, and cannot check.
  $("show-again").hidden = isReturning();
  $("leave-check").hidden = !isReturning();
  // For "prove", the title of the screen says it all.
  $("check-title").hidden = flow === "prove";
}

/** A guest who types the passphrase they wrote down on an earlier visit. */
const isReturning = () => flow === "prove";

/** Steps whose title is the one of the screen, whatever the flow. */
const STEP_TITLES = { "code-step": "invite.code_title", "words-step": "invite.words_title" };

/** The passphrase drawn for this person. Drawn once, forgotten when the steps are over. */
let drawnPassphrase = "";
let createdFile;

const SETUP_STEPS = ["name-step", "passphrase-step", "check-step", "code-step", "words-step", "done-step"];

function showStep(id) {
  for (const step of SETUP_STEPS) $(step).hidden = step !== id;
  // Outside of its own step, the passphrase is not in the page.
  $("drawn-passphrase").textContent = id === "passphrase-step" ? drawnPassphrase : "";
  resetPassphrase("copy");
  setStatus("name-status", "");
  setStatus("check-status", "");
  setStatus("copy-status", "");
  $("setup-screen").hidden = false;
  $("name-notice").hidden = true;
  $("update-offer").hidden = id !== "name-step";
  if (id === "name-step") showAbout();
  else hideAbout();
  $("setup-title").textContent = text(STEP_TITLES[id] ?? FLOWS[flow].title);
  if (STEP_TITLES[id]) $("setup-title").focus();
  // On a phone, only a returning guest gets the keyboard at once: the others have a text to read first.
  else if (id === "check-step" && (flow === "prove" || onComputer())) $("copy").focus();
  else $(id).querySelector("h2, input").focus();
  window.scrollTo(0, 0);
}

const ownerName = () => ({ firstName: $("first-name").value.trim(), lastName: $("last-name").value.trim() });

async function submitName(event) {
  event.preventDefault();
  const { firstName, lastName } = ownerName();
  if (!firstName || !lastName) {
    setStatus("name-status", text("create.missing_name"), true);
    $(firstName ? "last-name" : "first-name").focus();
    return;
  }
  try {
    await limitsKnown;
    if (refusedForLength($("name-step"), $("name-status"))) return;
    if (!drawnPassphrase) {
      setStatus("name-status", text("create.draw_wait"));
      drawnPassphrase = await askEngine($("name-step"), "drawPassphrase");
    }
  } catch {
    setStatus("name-status", text("create.unexpected"), true);
    return;
  }
  $("owner-name").textContent = text("create.owner", { name: `${firstName} ${lastName}` });
  showStep("passphrase-step");
}

async function submitCopy(event) {
  event.preventDefault();
  // As when opening a vault: only the case of A to Z is forgiven, never a space.
  const typed = $("copy").value.replace(/[a-z]/g, (letter) => letter.toUpperCase());
  if (!isReturning() && typed !== drawnPassphrase) {
    setStatus("check-status", text("create.mismatch"), true);
    $("copy").select();
    return;
  }
  if (flow === "create") await createVault(typed);
  else await showInvitation(typed);
}

async function createVault(typed) {
  setStatus("check-status", text("create.wait"));
  try {
    const version = currentTime();
    const argument = { ...ownerName(), passphrase: typed, version };
    const { json, owner } = await askEngine($("check-step"), "createVault", argument);
    createdFile = vaultFile(json, owner, version);
  } catch {
    setStatus("check-status", text("create.unexpected"), true);
    return;
  }
  drawnPassphrase = "";
  const creator = pageFileName();
  $("file-name").textContent = createdFile.name;
  // The name of the file looks like the name of the vault above, so that the two are easy to tell from the text.
  const [before, after] = text("create.done_delete", { creator: "\u0001" }).split("\u0001");
  $("delete-file").replaceChildren(...(creator
    ? [before, el("span", { className: "secret" }, creator), after]
    : [text("create.done_delete_unnamed")]));
  showStep("done-step");
  download(createdFile);
}

// ---------- invitation of a guest ----------

async function startInvitation() {
  setStatus("invite-status", text("create.draw_wait"));
  try {
    drawnPassphrase = await askEngine($("lock-screen"), "drawForGuest", vaultJson);
  } catch ({ message }) {
    setStatus("invite-status", guestError(message), true);
    return;
  }
  $("lock-screen").hidden = true;
  resetPassphrase("passphrase");
  setFlow("invite");
  showStep("passphrase-step");
}

/** Asks a returning guest for the passphrase written down earlier, to show the control words. */
function startProof() {
  $("lock-screen").hidden = true;
  resetPassphrase("passphrase");
  setFlow("prove");
  showStep("check-step");
}

async function showInvitation(passphrase) {
  setStatus("check-status", text(flow === "prove" ? "invite.prove_wait" : "invite.wait"));
  let invitation;
  try {
    invitation = await askEngine($("check-step"), "invite", { json: vaultJson, passphrase });
  } catch ({ message }) {
    setStatus("check-status", guestError(message), true);
    $("copy").select();
    return;
  }
  drawnPassphrase = "";
  $("invitation-code").textContent = invitation.code;
  showControlWords("guest-words", invitation.controlWords);
  showStep(flow === "prove" ? "words-step" : "code-step");
}

function guestError(code) {
  if (code === "unusable_passphrase") return text("invite.unusable_passphrase");
  return text(Object.hasOwn(UNLOCK_ERRORS, code) ? UNLOCK_ERRORS[code] : "vault.unexpected");
}

/** Shows the 4 control words as a numbered list, which looks nothing like a passphrase (spec I-09). */
function showControlWords(id, words) {
  $(id).replaceChildren(...words.map((word) => el("li", {}, word)));
}

async function copyCode() {
  const code = $("invitation-code");
  let copied = true;
  try {
    await navigator.clipboard.writeText(code.textContent);
  } catch {
    // No clipboard, or a refusal. The old command may still work, and leaves the code selected.
    getSelection().selectAllChildren(code);
    copied = document.execCommand("copy");
  }
  setStatus("copy-status", text(copied ? "invite.copied" : "invite.copy_refused"), !copied);
}

/** Leaves nothing of the guest in the page. */
function clearSetup() {
  drawnPassphrase = "";
  $("drawn-passphrase").textContent = "";
  $("invitation-code").textContent = "";
  $("guest-words").replaceChildren();
  resetPassphrase("copy");
}

// ---------- lock screen ----------

function showLockScreen() {
  unveil();
  $("idle-notice").hidden = true;
  $("idle-notice").textContent = text("lock.idle");
  for (const id of ["setup-screen", "vault-screen", "entry-screen", "person-screen", "update-screen"]) $(id).hidden = true;
  clearImport();
  // To update a file, one only opens it: its guests do not use this page.
  for (const id of ["or-line", "identity-card"]) $(id).hidden = Boolean(update);
  $("unlock-other").hidden = !update;
  $("unlock-title").textContent = text(update ? "update.unlock_title" : "unlock.title");
  showHint(update ? "" : text("unlock.hint"));
  $("vault-screen").replaceChildren();
  clearSetup();
  clearEntryForm();
  clearPersonForm();
  resetPassphrase("passphrase");
  showAbout();
  setStatus("unlock-status", "");
  setStatus("invite-status", "");
  $("lock-screen").hidden = false;
  $("passphrase").focus();
}

async function unlock(event) {
  event.preventDefault();
  setStatus("unlock-status", text("unlock.wait"));
  const argument = { json: vaultJson, passphrase: $("passphrase").value };
  let view;
  try {
    view = await askEngine($("unlock-form"), "unlock", argument);
  } catch ({ message }) {
    let key = Object.hasOwn(UNLOCK_ERRORS, message) ? UNLOCK_ERRORS[message] : "unlock.unexpected";
    // The usual message points at a button that the update does not show.
    if (update && message === "wrong_passphrase") key = "unlock.wrong_passphrase_update";
    setStatus("unlock-status", text(key), true);
    $("passphrase").select();
    return;
  }
  $("passphrase").value = "";
  if (update && !view.isOwner) {
    showUpdateRefusal(text("update.not_owner"), text("update.keep_file"));
    return;
  }
  $("lock-screen").hidden = true;
  hideAbout();
  // An update is not saved yet, even before the first edit.
  session = { view, search: "", chosen: undefined, peopleOpen: false, changed: Boolean(update), edited: false, update: update?.fileName, sent: fingerprints(view), saveStatus: el("div", { className: "save-status", tabIndex: -1 }) };
  session.saveStatus.setAttribute("role", "status");
  showVault();
  $("vault-screen").querySelector("h1").focus();
}

/** Asks first when changes would be lost. */
function askToLock(button) {
  if (!hasUnsavedWork()) return lock();
  askBefore(button, {
    question: text("vault.lock_unsaved"), confirm: text("vault.lock_anyway"), keep: text("vault.keep_editing"), action: lock,
  });
}

async function lock() {
  session = undefined;
  showLockScreen();
  try {
    await (await engine)("lock");
  } catch {
    // The engine stopped: its memory is already gone.
  }
}

// ---------- automatic lock (E-07) ----------

/** Idle time after which an open vault locks by itself. Change it here if testers ask. */
const IDLE_LOCK_MINUTES = 5;
/** How often the page looks at the clock. */
const IDLE_CHECK_MS = 5000;
/** What counts as something done. Not the mouse alone, which a desk can move. */
const ACTIVITY = ["pointerdown", "keydown", "input", "wheel", "touchstart", "touchmove", "scroll"];

let lastActivity = Date.now();
/** Where the owner was when the vault got hidden. Undefined while it is not hidden. */
let veiled;

/** Compares clock times rather than counting: a computer that slept is late as soon as it wakes up. */
function checkIdle() {
  if (Date.now() - lastActivity < IDLE_LOCK_MINUTES * 60_000) return;
  lastActivity = Date.now();
  leaveIdleScreen();
}

/** The first move after a long time must not count before the time is checked. */
function noteActivity() {
  checkIdle();
  lastActivity = Date.now();
}

/** Takes away from the screen what nobody should read on an unattended device. */
function leaveIdleScreen() {
  if (session) {
    if (veiled) return resetPassphrase("hidden-passphrase");
    if (hasUnsavedWork()) return hideVault();
    lock();
    $("idle-notice").hidden = false;
  } else if (drawnPassphrase) {
    removeDrawnWords();
  } else if (!$("check-step").hidden && !$("setup-screen").hidden) {
    showLockScreen(); // A returning guest typed their words and did not send them.
  } else {
    resetPassphrase("passphrase");
  }
}

/** No vault and no code exist yet for these words: forgetting them loses nothing. */
function removeDrawnWords() {
  drawnPassphrase = "";
  if (flow === "create") {
    showStep("name-step");
    $("name-notice").hidden = false;
    return;
  }
  showLockScreen();
  $("idle-notice").textContent = text("lock.words_removed");
  $("idle-notice").hidden = false;
}

/** Hides the vault and keeps everything, because something is not saved. */
function hideVault() {
  veiled = { focused: document.activeElement, scroll: window.scrollY };
  document.body.classList.add("veiled");
  $("hidden-screen").hidden = false;
  resetPassphrase("hidden-passphrase");
  setStatus("hidden-status", "");
  $("hidden-leave").replaceChildren(button(text("vault.lock_anyway"), (asked) => askBefore(asked, {
    question: text("vault.lock_unsaved"), confirm: text("vault.lock_anyway"), keep: text("hidden.keep"), action: lock,
  })));
  $("hidden-title").focus();
}

function unveil() {
  veiled = undefined;
  document.body.classList.remove("veiled");
  $("hidden-screen").hidden = true;
  resetPassphrase("hidden-passphrase");
}

async function showHiddenVault(event) {
  event.preventDefault();
  setStatus("hidden-status", text("unlock.wait"));
  const argument = { json: vaultJson, passphrase: $("hidden-passphrase").value };
  let owner = false;
  let failure = "wrong_passphrase";
  try {
    owner = await askEngine($("hidden-form"), "isOwnerPassphrase", argument);
  } catch ({ message }) {
    failure = message;
  }
  if (!veiled) return; // Locked in the meantime.
  if (!owner) {
    // No "Prove my identity" button here: the first advice only.
    const key = failure === "wrong_passphrase" ? "unlock.wrong_passphrase_update" : "unlock.unexpected";
    setStatus("hidden-status", text(key), true);
    $("hidden-passphrase").select();
    return;
  }
  const { focused, scroll } = veiled;
  unveil();
  focused.focus();
  window.scrollTo(0, scroll);
}

// ---------- vault screen ----------

/**
 * What is open: `view` as given by the engine, `changed` when the vault differs from the last file,
 * `sent` what each beneficiary sees in the last file, by identifier, `saveStatus` the element that tells how
 * the last save went, `search` what is typed to filter the entries, `chosen` the entry shown under their list and `choose`
 * what shows another one (undefined with a few entries), `imported` the summary of an import not saved yet,
 * `edited` whether the owner changed something since
 * the file, `update` the name of the older file while its update is not saved, `peopleOpen` whether the long list of
 * beneficiaries is unfolded, `editing` tells whether the open form of a person holds changes. Undefined
 * when the vault is locked.
 */
let session;

/** Creates an element. Children are nodes or plain text, never HTML. */
function el(tag, properties, ...children) {
  const node = Object.assign(document.createElement(tag), properties);
  node.append(...children);
  return node;
}

function button(label, onClick, className = "secondary") {
  const node = el("button", { type: "button", className }, label);
  node.addEventListener("click", () => onClick(node));
  return node;
}

/** Replaces a button by a question, in the page. The safe answer brings the button back. */
function askBefore(asked, { question, confirm, keep, action }) {
  const back = button(keep, () => {
    panel.replaceWith(asked);
    asked.focus();
  });
  const panel = el("div", { className: "question" },
    el("p", { className: "warning" }, question),
    el("div", { className: "actions" }, back, button(confirm, action, "danger")));
  panel.setAttribute("role", "group");
  asked.replaceWith(panel);
  back.focus();
}

/** Draws the opened vault again. Entries that were open stay open. */
function showVault() {
  const { view } = session;
  session.editing = undefined; // The form of a person does not survive a new drawing.
  const open = new Set([...$("vault-screen").querySelectorAll("details[data-id][open]")].map((card) => card.dataset.id));
  const title = el("h1", { tabIndex: -1 }, text("vault.opened_as", { name: view.name }));
  const parts = [el("div", { className: "card top" }, title, button(text("vault.lock"), askToLock))];
  if (view.damagedCount > 0) parts.push(damagedCard(view));
  if (view.isOwner) parts.push(saveBar(), session.saveStatus, ...[session.imported].filter(Boolean), ...beneficiaryList(view.beneficiaries));
  const empty = view.entries.length === 0 && view.damagedCount === 0;
  if (view.entries.length > 0 || empty) parts.push(el("h2", {}, text("entry.list")));
  const actions = view.isOwner
    ? el("div", { className: "actions entry-actions" }, button(text("entry.add"), addEntry), button(text("import.button"), chooseCsv))
    : undefined;
  // In an empty vault the buttons sit in the card that says so, as "Add a beneficiary" does in its own.
  if (empty) {
    parts.push(el("div", { className: "card no-entry" }, el("p", {}, text(view.isOwner ? "vault.empty_owner" : "vault.empty")), ...[actions].filter(Boolean)));
  } else if (actions) parts.push(actions);
  session.choose = undefined;
  if (view.entries.length >= ENTRY_SEARCH_FROM) parts.push(...entryList(view.entries));
  else {
    session.search = "";
    parts.push(...view.entries.map((entry) => Object.assign(entryCard(entry), { open: open.has(entry.id) })));
  }
  parts.push(el("p", { id: "open-version", className: "muted" }, versionText()));
  $("vault-screen").replaceChildren(...parts);
  $("vault-screen").hidden = false;
}

/**
 * Returns the entries as a list with a search field, one line each, and the chosen entry below it
 * (spec V-12). `session.choose` chooses an entry from elsewhere.
 */
function entryList(entries) {
  const below = el("div", {});
  const rows = entries.map((entry) => {
    const pick = button(entry.title, () => choose(session.chosen === entry.id ? undefined : entry.id), "name");
    pick.dataset.entry = entry.id;
    return { entry, pick, row: el("li", {}, pick), name: searchable(entry.title) };
  });
  // The card is built when chosen only: a password shown before is hidden again.
  const choose = (id) => {
    session.chosen = id;
    for (const { entry, pick } of rows) pick.setAttribute("aria-expanded", String(entry.id === id));
    const chosen = rows.find(({ entry }) => entry.id === id);
    below.replaceChildren(...(chosen ? [Object.assign(entryCard(chosen.entry), { open: true })] : []));
  };
  session.choose = choose;
  choose(session.chosen);

  const list = el("ul", { className: "options entries" }, ...rows.map(({ row }) => row));
  list.style.setProperty("--rows", ENTRY_ROWS_IN_SIGHT);
  const found = el("p", { className: "muted" });
  found.setAttribute("role", "status");
  const filter = (wanted) => {
    for (const { row, name } of rows) row.hidden = !name.includes(wanted);
    const shown = rows.filter(({ row }) => !row.hidden).length;
    list.hidden = shown === 0;
    // No card for an entry that the search leaves out.
    if (rows.some(({ entry, row }) => entry.id === session.chosen && row.hidden)) choose(undefined);
    found.textContent = wanted ? text("entry.found", { shown, count: rows.length }) : text("entry.count", { count: rows.length });
  };
  const search = titleSearch(session.search, (wanted) => {
    session.search = search.value;
    filter(wanted);
  });
  search.id = "entry-search";
  filter(searchable(session.search.trim()));
  return [search, found, list, below];
}

/** Shows every entry again, before the page points at some of them. */
function clearEntrySearch() {
  const search = $("entry-search");
  if (!search) return;
  search.value = "";
  search.dispatchEvent(new Event("input"));
}

const cardOf = (id) => [...$("vault-screen").querySelectorAll("details[data-id]")].find((card) => card.dataset.id === id);

/** Puts the focus on an entry, with its card open unless `open` is false. */
function showEntry(id, { open = true } = {}) {
  if (session.choose) {
    const pick = [...$("vault-screen").querySelectorAll("[data-entry]")].find((node) => node.dataset.entry === id);
    if (pick.parentElement.hidden) clearEntrySearch();
    session.choose(open ? id : undefined);
    const list = pick.closest("ul");
    list.scrollTop += pick.getBoundingClientRect().top - list.getBoundingClientRect().top;
    if (!open) {
      pick.focus();
      pick.scrollIntoView({ block: "center" });
      return;
    }
  }
  const card = cardOf(id);
  card.open = open;
  card.querySelector("summary").focus();
  card.scrollIntoView({ block: "center" });
}

function damagedCard(view) {
  const card = el("div", { id: "damaged", className: "card", tabIndex: -1 },
    el("p", { className: "error" }, text("vault.damaged", { count: view.damagedCount })));
  if (!view.isOwner) {
    card.setAttribute("role", "alert");
    return card;
  }
  const accept = async () => {
    try {
      await askEngine($("vault-screen"), "acceptLoss");
    } catch {
      showSaveStatus(true, text("vault.unexpected"));
      return;
    }
    view.damagedCount = 0;
    const notice = el("p", { id: "loss-accepted", className: "card warning", tabIndex: -1 }, text("vault.loss_accepted"));
    card.replaceWith(notice);
    showSaveStatus(false);
    markChanged();
    notice.focus();
  };
  card.append(el("p", {}, text("vault.damaged_owner")), button(text("vault.accept_loss"), accept, "danger"));
  return card;
}

// ---------- save ----------

/** The bar of a vault taken from an older file: it asks whether this file is the latest one (A-10). */
function updateBar() {
  const banner = el("div", { id: "unsaved", className: "warning" },
    el("div", {}, text("update.not_updated")), el("div", {}, text("update.latest")));
  banner.setAttribute("role", "status");
  const other = button(text("update.other_file"), (asked) => {
    if (!session.edited) return $("update-file").click();
    askBefore(asked, {
      question: text("vault.lock_unsaved"), confirm: text("update.other_file"), keep: text("vault.keep_editing"),
      action: () => $("update-file").click(),
    });
  });
  return el("div", { id: "save-bar", className: "card" }, banner,
    el("p", {}, versionText()), el("p", {}, text("update.check")),
    el("div", { className: "actions" }, button(text("vault.save"), saveVault, ""), other));
}

function saveBar() {
  if (session.update) return updateBar();
  const banner = el("p", { id: "unsaved", className: "warning", hidden: !session.changed }, text("vault.unsaved"));
  banner.setAttribute("role", "status");
  const bar = el("div", { id: "save-bar", className: "card top" }, banner, button(text("vault.save"), saveVault, ""));
  bar.classList.toggle("sticky", session.changed);
  return bar;
}

/** Tells that the vault differs, or not, from the last file. */
function markChanged(changed = true) {
  // "Use this file from now on" is no longer true once something changed again.
  if (changed && !session.changed && !session.saveStatus.classList.contains("error")) showSaveStatus(false);
  session.changed = changed;
  session.edited = changed;
  // The save bar is not there while the form of an entry is open.
  if ($("save-bar")) {
    $("unsaved").hidden = !changed;
    // The bar of an update is too tall to stay over the lists.
    $("save-bar").classList.toggle("sticky", changed && !session.update);
  }
}

/** Tells how a save went, in paragraphs or other nodes. Without any, the message disappears. */
function showSaveStatus(isError, ...parts) {
  const { saveStatus } = session;
  saveStatus.className = parts.length ? "card save-status" : "save-status";
  saveStatus.classList.toggle("error", isError);
  saveStatus.replaceChildren(...parts.map((part) => (part instanceof Node ? part : el("p", {}, part))));
  if (!parts.length) return;
  saveStatus.focus();
  saveStatus.scrollIntoView({ block: "center" });
}

/** Returns what each beneficiary sees, as one text per person, to tell later whether it changed. */
function fingerprints({ isOwner, entries, beneficiaries }) {
  if (!isOwner) return new Map();
  const byId = [...entries].sort((a, b) => a.id.localeCompare(b.id));
  return new Map(beneficiaries.map((person) => {
    const seen = byId.filter(({ visibleTo }) => visibleTo.includes(person.id));
    // Without `visibleTo`: giving an entry to Han changes nothing for Anna.
    return [person.id, JSON.stringify(seen.map((entry) => [entry.id, ...ENTRY_FIELDS.map((field) => entry[field])]))];
  }));
}

/**
 * Refuses an action that would draw the vault again and lose what was changed in the form of a person.
 * Returns whether it refused.
 */
function refusedForOpenForm() {
  if (!session.editing?.()) return false;
  showSaveStatus(true, text("person.edit_open"));
  return true;
}

/** Writes the opened vault in a new file. The vault stays open. */
async function saveVault() {
  if (refusedForOpenForm()) return;
  let saved;
  try {
    saved = await askEngine($("vault-screen"), "save", currentTime());
  } catch (error) {
    showRefusal(error);
    return;
  }
  const file = vaultFile(saved.json, saved.owner, saved.version);
  vaultJson = saved.json;
  vaultOwner = saved.owner;
  const replaced = session.update;
  session.update = undefined;
  update = undefined;
  $("open-version").textContent = versionText();
  $("loss-accepted")?.remove(); // It spoke about this save.
  markChanged(false);
  session.imported = undefined; // Its advice was to save.
  // A question such as "Lock and lose my changes" would stay on screen, and no longer be true.
  showVault();
  const { beneficiaries } = session.view;
  if (replaced) {
    updatedFile = file.name;
    session.sent = fingerprints(session.view);
    showSaveStatus(false, ...updatedParts(file.name, replaced, beneficiaries, saved.clockBehind), saveAgain(file));
    download(file);
    return;
  }
  const opened = updatedFile ?? pageFileName();
  if (updatedFile) updatedFile = file.name;
  const parts = [
    text("vault.saved"),
    el("p", { className: "value secret" }, file.name),
    opened ? text("vault.saved_replaces") : text("vault.saved_replaces_unnamed"),
  ];
  // Both names look the same and stand alone on a line, so that the two files are easy to tell apart.
  if (opened) parts.push(el("p", { className: "value secret" }, opened));
  const before = session.sent;
  session.sent = fingerprints(session.view);
  const tellToSend = (people, question, why) => {
    if (people.length === 0) return;
    const names = people.map((person) => el("li", {}, listName(person)));
    parts.push(el("p", { className: "warning" }, question), el("ul", {}, ...names), why);
  };
  tellToSend(beneficiaries.filter(({ id }) => !before.has(id)), text("vault.saved_send"), text("vault.saved_send_why"));
  tellToSend(beneficiaries.filter(({ id }) => before.has(id) && before.get(id) !== session.sent.get(id)),
    text("vault.saved_send_changed"), text("vault.saved_send_changed_why"));
  if (saved.clockBehind) parts.push(el("p", { className: "warning" }, text("vault.clock_behind")));
  showSaveStatus(false, ...parts, saveAgain(file));
  download(file);
}

/**
 * For a download that failed without a word. A second "Save" would write another file, and its
 * message would no longer name the people to send it to.
 */
function saveAgain(file) {
  return el("div", { className: "actions" }, button(text("vault.save_again"), () => download(file)));
}

/**
 * The message after an update. Everybody gets the new file, although no view changed: the page
 * changed for all of them.
 */
function updatedParts(newFile, oldFile, people, clockBehind) {
  const name = (file) => el("p", { className: "value secret" }, file);
  const parts = [text("update.done"), text("update.new_file"), name(newFile)];
  if (people.length) {
    const names = el("ul", { className: people.length >= DROPDOWN_FROM ? "options" : "" },
      ...people.map((person) => el("li", {}, listName(person))));
    const summary = () => text("people.count", {
      count: people.length, names: people.slice(0, NAMES_SHOWN).map((person) => person.name).join(", ") + ", ...",
    });
    parts.push(el("p", { className: "warning" }, text("update.send")),
      people.length >= DROPDOWN_FROM ? el("details", { className: "picker" }, el("summary", {}, summary()), names) : names);
  }
  parts.push(el("p", { className: "warning" }, text("update.delete_old")), name(oldFile));
  if (clockBehind) parts.push(el("p", { className: "warning" }, text("vault.clock_behind")));
  return parts;
}

/** Explains why the engine refused to save, and what to do. */
function showRefusal({ message, entryIds }) {
  if (message === "damaged_entries") {
    showSaveStatus(true, text("vault.save_damaged"));
    $("damaged").scrollIntoView({ block: "center" });
  } else if (message === "orphan_entries") {
    const titles = session.view.entries.filter(({ id }) => entryIds.includes(id)).map(({ title }) => el("li", {}, title));
    clearEntrySearch();
    // The message names them all. A long list shows one at a time.
    if (session.choose) session.choose(entryIds[0]);
    else for (const id of entryIds) cardOf(id).open = true;
    showSaveStatus(true, text("vault.save_orphans"), el("ul", {}, ...titles), text("vault.save_orphans_fix"));
  } else {
    showSaveStatus(true, text("vault.unexpected"));
  }
}

function hasUnsavedWork() {
  return Boolean(session) && (session.changed || entryFormChanged() || personFormStarted() || Boolean(session.editing?.()));
}

// ---------- beneficiaries ----------

/** Above this number, names are easily confused and the page warns (spec V-09). Not a limit. */
const MANY_BENEFICIARIES = 10;

function warnIfMany(count) {
  if (count <= MANY_BENEFICIARIES) return [];
  return [el("p", { className: "warning" }, text("person.many", { count: MANY_BENEFICIARIES }))];
}

function beneficiaryList(people) {
  let content;
  if (people.length >= DROPDOWN_FROM) content = foldedPeople(people);
  else if (people.length) content = [el("ul", { className: "people" }, ...people.map(beneficiaryRow))];
  else content = [el("p", { className: "first" }, text("person.none"))];
  return [
    el("h2", {}, text("person.list")),
    el("div", { className: "card" }, ...content, ...warnIfMany(people.length), button(text("person.add"), addPerson)),
  ];
}

/** The name of a person in a list, "LAST, First". A sentence uses `name`, "First LAST" (spec V-08). */
const listName = ({ firstName, lastName }) => `${lastName.toUpperCase()}, ${firstName}`;

/** Returns the buttons that change or remove a person. `show` puts a form or a question in sight. */
function personActions(person, show) {
  return [
    button(text("person.edit"), () => askEdit(person, show)),
    button(text("person.remove"), () => askRemoval(person, show)),
  ];
}

/** One beneficiary of a short list: the form or the question takes the place of their row. */
function beneficiaryRow(person) {
  const row = el("li", {});
  const show = (content) => {
    const panel = el("li", {}, content);
    row.replaceWith(panel);
    return () => {
      panel.replaceWith(row);
      row.querySelector("button").focus();
    };
  };
  row.append(el("div", { className: "person" }, el("span", {}, listName(person)), ...personActions(person, show)));
  return row;
}

/**
 * A long list of beneficiaries, folded (spec V-10). The buttons are on the chosen row only, and the
 * form or the question is below the list, where it has room.
 */
function foldedPeople(people) {
  const names = people.map(({ name }) => name);
  const summary = names.slice(0, NAMES_SHOWN).join(", ") + (names.length > NAMES_SHOWN ? ", ..." : "");
  const dropdown = el("details", { className: "picker", open: session.peopleOpen },
    el("summary", {}, text("people.count", { count: people.length, names: summary })));
  dropdown.addEventListener("toggle", () => { session.peopleOpen = dropdown.open; });
  const below = el("div", {});
  let actions;
  const rows = people.map((person) => {
    const row = el("li", { className: "person" });
    const show = (content) => {
      below.replaceChildren(content);
      return () => {
        below.replaceChildren();
        chosen.focus();
      };
    };
    const chosen = button(listName(person), () => {
      const same = actions?.parentNode === row;
      actions?.previousSibling.setAttribute("aria-expanded", "false");
      actions?.remove();
      actions = undefined;
      if (same) return;
      actions = el("div", { className: "actions" }, ...personActions(person, show));
      chosen.setAttribute("aria-expanded", "true");
      row.append(actions);
    }, "name");
    chosen.setAttribute("aria-expanded", "false");
    row.append(chosen);
    return { name: searchable(`${person.name}\n${listName(person)}`), label: row };
  });
  const more = people.length > ROWS_IN_SIGHT
    ? el("p", { className: "muted" }, text("people.scroll", { count: people.length }))
    : "";
  if (people.length > SEARCH_ABOVE) dropdown.append(searchField(rows, more));
  dropdown.append(el("ul", { className: "options" }, ...rows.map(({ label }) => label)), more);
  return [dropdown, below];
}

/** Closes the form of a person, if one is open, and gives up what was changed in it. */
const closePersonEdit = () => $("edit-person")?.querySelector("button.cancel").click();

/** Changes the name of a person and the entries they see. */
function askEdit(person, show) {
  const field = (id, key, value) => {
    const input = el("input", { id, type: "text", value, autocomplete: "off", spellcheck: false });
    input.setAttribute("autocapitalize", "words");
    input.dataset.limit = key === "person.first_name" ? "firstName" : "lastName";
    return [el("label", { htmlFor: id }, text(key)), input];
  };
  // One form at a time, so that the identifiers of its fields stay unique.
  closePersonEdit();
  const [firstLabel, first] = field("edit-first-name", "person.first_name", person.firstName);
  const [lastLabel, last] = field("edit-last-name", "person.last_name", person.lastName);
  const { entries } = session.view;
  const before = entries.filter(({ visibleTo }) => visibleTo.includes(person.id)).map(({ id }) => id);
  const unseen = el("div", {});
  const warn = () => unseen.replaceChildren(...unseenWarning(choice.ticked(), person.id, "person.edit_unseen_fix"));
  // A long list calls back while it is built, before `choice` has its value: `let` keeps that readable.
  let choice;
  choice = entries.length ? entryChoice(text("person.entries"), entries, before, () => choice && warn()) : undefined;
  const ticked = () => choice?.ticked() ?? [];
  const changed = () => first.value.trim() !== person.firstName || last.value.trim() !== person.lastName
    || ticked().join() !== before.join();
  const status = el("p", { className: "status error" });
  status.setAttribute("role", "status");
  const cancel = el("button", { type: "button", className: "secondary cancel" }, text("entry.cancel"));
  const form = el("form", { id: "edit-person", className: "question", autocomplete: "off", tabIndex: -1 },
    firstLabel, first, lastLabel, last, choice ?? "", unseen, status,
    el("div", { className: "actions" }, el("button", { type: "submit" }, text("entry.apply")), cancel));
  if (choice) warn();
  const restore = show(form);
  tooLongIn(form);
  const close = () => {
    session.editing = undefined;
    restore();
  };
  session.editing = changed;
  cancel.addEventListener("click", close);
  clearOnceNamed(status, "person.missing_name", first, last);
  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (!changed()) return close();
    if (refusedForLength(form, status)) return;
    const argument = { id: person.id, firstName: first.value, lastName: last.value, entries: ticked() };
    try {
      session.view = await askEngine(form, "editBeneficiary", argument);
    } catch ({ message }) {
      const known = ["duplicate_name", "invalid_name", "too_long"].includes(message);
      status.textContent = text(known ? PERSON_ERRORS[message][0] : "vault.unexpected");
      return;
    }
    const { name } = session.view.beneficiaries.find(({ id }) => id === person.id);
    showChange(text("person.edited", { name }));
  });
  if (onComputer()) first.focus();
  else form.focus();
}

/**
 * Says what a removal does and does not do (spec S-08), and offers to give to others the entries that
 * nobody else would see (spec V-03).
 */
function askRemoval(person, show) {
  closePersonEdit();
  const { entries, beneficiaries } = session.view;
  const { name } = person;
  const seen = entries.filter(({ visibleTo }) => visibleTo.includes(person.id));
  const others = beneficiaries.filter(({ id }) => id !== person.id);
  // With nobody left, no entry needs a reader.
  const orphans = others.length ? seen.filter(({ visibleTo }) => visibleTo.length === 1) : [];
  const titles = (list) => el("p", {}, list.map(({ title }) => title).join(", "));
  const unsaved = !session.sent.has(person.id);
  const parts = [el("p", { className: "warning" }, text(unsaved ? "person.remove_unsaved" : "person.remove_question", { name }))];
  // A person who is in no file yet has seen nothing.
  if (!unsaved && seen.length) parts.push(el("p", {}, text("person.remove_seen", { name })), titles(seen), el("p", {}, text("person.remove_advice")));
  let heirs;
  if (orphans.length) {
    heirs = peopleChoice(text("person.heirs"), others, []);
    parts.push(el("p", { className: "warning" }, text("person.remove_orphans")), titles(orphans), heirs,
      el("p", {}, text("person.remove_orphans_fix")));
  }
  const keep = el("button", { type: "button", className: "secondary" }, text("person.keep"));
  const confirm = el("button", { type: "button", className: "danger" }, text("person.remove"));
  parts.push(el("div", { className: "actions" }, keep, confirm));
  const panel = el("div", { className: "question" }, ...parts);
  panel.setAttribute("role", "group");
  const restore = show(panel);
  keep.addEventListener("click", restore);
  confirm.addEventListener("click", () => removePerson(person, {
    entries: orphans.map(({ id }) => id),
    heirs: heirs?.ticked() ?? [],
  }));
  keep.focus();
}

async function removePerson({ id, name }, gift) {
  if (refusedForOpenForm()) return;
  try {
    session.view = await askEngine($("vault-screen"), "removeBeneficiary", { id, ...gift });
  } catch {
    showSaveStatus(true, text("vault.unexpected"));
    return;
  }
  showChange(text("person.removed", { name }));
}

/** Draws the vault again after a change to the people, and says that the file does not have it yet. */
function showChange(message) {
  showVault();
  markChanged();
  showSaveStatus(false, message);
}

// ---------- choice of people ----------

/** From this number of beneficiaries, the checkboxes go in a dropdown (spec V-10). */
const DROPDOWN_FROM = 5;
/** Above this number, the dropdown has a search field. */
const SEARCH_ABOVE = 10;
/** Rows that the open dropdown shows before it scrolls: see .options in style.css. */
const ROWS_IN_SIGHT = 5;
/** Names shown in the closed dropdown, before "...". */
const NAMES_SHOWN = 3;

/** Lower case without accents, to search a name. */
const searchable = (value) => value.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();

/**
 * Returns a fieldset with one checkbox per person, all in sight or in a dropdown. Its `ticked()`
 * gives the identifiers of the people ticked. `onChange` may return a promise, and may undo the tick.
 */
function peopleChoice(legend, people, ids, onChange = () => {}) {
  const ticked = new Set(ids);
  const fieldset = el("fieldset", {}, el("legend", {}, legend));
  fieldset.ticked = () => people.filter(({ id }) => ticked.has(id)).map(({ id }) => id);
  const summary = el("summary", {});
  const summarize = () => {
    const chosen = people.filter(({ id }) => ticked.has(id)).map(({ name }) => name);
    const names = chosen.slice(0, NAMES_SHOWN).join(", ") + (chosen.length > NAMES_SHOWN ? ", ..." : "");
    summary.textContent = chosen.length ? text("people.count", { count: chosen.length, names }) : text("people.nobody");
  };
  const checkbox = (person) => {
    const box = el("input", { type: "checkbox", value: person.id, checked: ticked.has(person.id) });
    const note = () => {
      if (box.checked) ticked.add(person.id);
      else ticked.delete(person.id);
      summarize();
    };
    box.addEventListener("change", async () => {
      note();
      await onChange(person.id, box);
      note();
    });
    return el("label", { className: "check" }, box, " ", el("span", {}, listName(person)));
  };
  const count = session.view.beneficiaries.length;
  if (count < DROPDOWN_FROM) {
    fieldset.append(...people.map(checkbox));
    return fieldset;
  }
  summarize();
  const list = el("div", { className: "options" });
  const dropdown = el("details", { className: "picker" }, summary);
  let labels;
  // Built at the first opening only: with many people, one list per entry would freeze the page.
  dropdown.addEventListener("toggle", () => {
    if (labels || !dropdown.open) return;
    // Found by "han solo" as well as by "solo, han".
    labels = people.map((person) => ({ name: searchable(`${person.name}\n${listName(person)}`), label: checkbox(person) }));
    list.append(...labels.map(({ label }) => label));
    const more = people.length > ROWS_IN_SIGHT
      ? el("p", { className: "muted" }, text("people.scroll", { count: people.length }))
      : "";
    if (count > SEARCH_ABOVE) dropdown.append(searchField(labels, more));
    dropdown.append(list, more);
  });
  fieldset.append(dropdown);
  return fieldset;
}

/** Returns the field that filters the names of a dropdown. `more` speaks of the whole list. */
function searchField(labels, more) {
  const search = el("input", { type: "text", placeholder: text("people.search"), autocomplete: "off", spellcheck: false });
  search.setAttribute("aria-label", text("people.search"));
  search.addEventListener("input", () => {
    const wanted = searchable(search.value.trim());
    for (const { name, label } of labels) label.hidden = !name.includes(wanted);
    if (more) more.hidden = wanted !== "";
  });
  // In the form of an entry, Enter would save the entry.
  search.addEventListener("keydown", (event) => {
    if (event.key === "Enter") event.preventDefault();
  });
  return search;
}

// ---------- choice of entries ----------

/** From this number of entries, they are in a list with a search field (spec V-11, V-12, F-46). */
const ENTRY_SEARCH_FROM = 5;
/** Rows that the list of the vault screen shows before it scrolls. Change it here only. */
const ENTRY_ROWS_IN_SIGHT = 5;
/** Titles that a warning names before it only counts the others. */
const TITLES_NAMED = 5;

/** Returns a search field for entry titles. `onSearch` gets what is typed, ready to compare. */
function titleSearch(value, onSearch) {
  const search = el("input", { type: "text", value, placeholder: text("entries.search"), autocomplete: "off", spellcheck: false });
  search.setAttribute("aria-label", text("entries.search"));
  search.addEventListener("input", () => onSearch(searchable(search.value.trim())));
  search.addEventListener("keydown", (event) => {
    if (event.key === "Enter") event.preventDefault();
  });
  return search;
}

/**
 * Returns a fieldset with one checkbox per entry. With many entries, they are in a list that can be
 * searched and ticked as a whole. Its `ticked()` gives the identifiers of the entries ticked.
 */
function entryChoice(legend, entries, ids, onChange = () => {}) {
  const rows = entries.map(({ id, title }) => {
    const box = el("input", { type: "checkbox", value: id, checked: ids.includes(id) });
    return { box, name: searchable(title), label: el("label", { className: "check" }, box, " ", el("span", {}, title)) };
  });
  const fieldset = el("fieldset", {}, el("legend", {}, legend));
  fieldset.ticked = () => rows.filter(({ box }) => box.checked).map(({ box }) => box.value);
  const labels = rows.map(({ label }) => label);
  if (entries.length < ENTRY_SEARCH_FROM) {
    for (const { box } of rows) box.addEventListener("change", onChange);
    fieldset.append(...labels);
    return fieldset;
  }

  const count = el("p", { className: "muted" });
  count.setAttribute("role", "status");
  const changed = () => {
    count.textContent = text("entries.ticked", { ticked: fieldset.ticked().length, count: entries.length });
    onChange();
  };
  for (const { box } of rows) box.addEventListener("change", changed);

  let wanted = "";
  const only = el("input", { type: "checkbox" });
  const shown = () => rows.filter(({ label }) => !label.hidden);
  // "All" means the rows shown: after a search, the entries found.
  const setShown = (checked) => {
    for (const { box } of shown()) box.checked = checked;
    changed();
  };
  const tick = button("", () => setShown(true));
  const untick = button("", () => setShown(false));
  const none = el("p", { className: "muted" }, text("entries.none_found"));
  const filter = () => {
    for (const { box, name, label } of rows) label.hidden = !name.includes(wanted) || (only.checked && !box.checked);
    const found = shown().length;
    tick.textContent = text("entries.tick_shown", { count: found });
    untick.textContent = text("entries.untick_shown", { count: found });
    none.hidden = found > 0;
  };
  const search = titleSearch("", (value) => {
    wanted = value;
    filter();
  });
  // Lists everything ticked, so the search does not hide a part of it.
  only.addEventListener("change", () => {
    search.value = wanted = "";
    filter();
  });
  fieldset.append(count, search,
    el("label", { className: "check" }, only, " ", el("span", {}, text("entries.ticked_only"))),
    el("div", { className: "actions" }, tick, untick),
    el("div", { className: "options" }, ...labels), none);
  filter();
  changed();
  return fieldset;
}

// ---------- new beneficiary ----------

/** Text of each refusal of the engine, and the step where the owner can do something about it. */
const PERSON_ERRORS = {
  invalid_code: ["person.invalid_code", "received"],
  foreign_code: ["person.foreign_code", "received"],
  passphrase_in_use: ["person.passphrase_in_use", "received"],
  invalid_name: ["person.missing_name", "details"],
  duplicate_name: ["person.duplicate_name", "details"],
  too_many_beneficiaries: ["person.too_many", "details"],
  too_long: ["limit.refused", "details"],
};

const personFormStarted = () => !$("person-screen").hidden && $("received-code").value.trim() !== "";

function clearPersonForm() {
  clearTimeout(codeTimer);
  for (const id of ["received-code", "person-first-name", "person-last-name"]) $(id).value = "";
  for (const id of ["person-top", "owner-words", "person-entries", "person-unseen"]) $(id).replaceChildren();
  tooLongIn($("details-step")); // Hides the counts of the emptied fields.
}

function addPerson() {
  if (refusedForOpenForm()) return;
  clearPersonForm();
  const title = el("h1", {}, text("person.add"));
  $("person-top").replaceChildren(title, button(text("vault.lock"), askToLock));
  const { entries, beneficiaries } = session.view;
  $("person-entries").replaceChildren(
    ...warnIfMany(beneficiaries.length + 1),
    entries.length
      ? entryChoice(text("person.entries"), entries, [], showUnseen)
      : el("p", {}, text("person.no_entries")));
  showUnseen();
  $("vault-screen").hidden = true;
  $("person-screen").hidden = false;
  showPersonStep("received-step");
}

const tickedEntries = () => $("person-entries").querySelector("fieldset")?.ticked() ?? [];

/**
 * Returns a warning about the entries that would block the next save, because no beneficiary would
 * see them (spec V-03), when the person `id` sees the `ticked` ones. Nothing when all are seen.
 */
function unseenWarning(ticked, id, fix) {
  const unseen = session.view.entries.filter((entry) =>
    entry.visibleTo.every((person) => person === id) && !ticked.includes(entry.id));
  if (unseen.length === 0) return [];
  // Before anything is ticked, this can be every entry of the vault.
  const titles = unseen.slice(0, TITLES_NAMED).map(({ title }) => el("li", {}, title));
  if (unseen.length > TITLES_NAMED) titles.push(el("li", {}, text("person.unseen_more", { count: unseen.length - TITLES_NAMED })));
  return [el("p", { className: "warning" }, text("person.unseen")), el("ul", {}, ...titles), el("p", {}, text(fix))];
}

function showUnseen() {
  $("person-unseen").replaceChildren(...unseenWarning(tickedEntries(), undefined, "person.unseen_fix"));
}

function showPersonStep(id) {
  for (const step of ["received-step", "compare-step", "differ-step", "details-step"]) $(step).hidden = step !== id;
  setStatus("received-status", "");
  setStatus("details-status", "");
  if (id === "details-step" && onComputer()) $("person-first-name").focus();
  else $(id).querySelector("h2").focus();
  window.scrollTo(0, 0);
}

function showPersonError(code) {
  const [key, step] = Object.hasOwn(PERSON_ERRORS, code) ? PERSON_ERRORS[code] : ["vault.unexpected"];
  if (step && $(`${step}-step`).hidden) showPersonStep(`${step}-step`);
  const shown = $("received-step").hidden ? "details" : "received";
  setStatus(`${shown}-status`, text(key), true);
  if (shown === "received") $("received-code").select();
  else $("person-first-name").select();
}

// What a mail program may add to a code or change in it: blanks, hyphens and dashes of all kinds,
// and characters that cannot be seen. Everything else is refused (spec I-10).
const CODE_SEPARATORS = /[\s\-\u00ad\u200b-\u200d\u2010-\u2015\u2060\u2212\ufeff]/g;
/** Letters and digits of a code: "KL1" and 64 characters, see docs/FORMAT-v1.md. */
const CODE_LENGTH = 67;
/** Time without typing before the field is checked. A paste is checked at once. */
const TYPING_PAUSE_MS = 1000;
let codeTimer;

/** Returns the key of the text that says why this cannot be a code, without asking the engine. */
function codeShapeError(compact) {
  if (compact.split("KL1").length > 2) return "person.two_codes";
  if (!/^[A-Z0-9]*$/.test(compact)) return "person.code_other";
  if (!compact.startsWith("KL1")) return compact.includes("KL1") ? "person.code_other" : "person.not_code";
  if (compact.length > CODE_LENGTH) return "person.code_other";
  return compact.length < CODE_LENGTH ? "person.invalid_code" : undefined;
}

/** Says that somebody of the vault has this code already, and what to do. */
function codeTaken(holder) {
  if (holder === "owner") return text("person.code_mine");
  const { name } = session.view.beneficiaries.find(({ id }) => id === holder);
  // A person added since the last file is not in it yet.
  return text(session.sent.has(holder) ? "person.code_taken" : "person.code_taken_unsaved", { name });
}

/**
 * Checks the field as it is now, says what is wrong, and rewrites a good code in its normal form.
 * Returns whether the code can be used.
 */
async function checkReceivedCode() {
  clearTimeout(codeTimer);
  const field = $("received-code");
  const typed = field.value;
  // Only A to Z is turned into capitals: other letters must stay refused.
  const compact = typed.replace(CODE_SEPARATORS, "").replace(/[a-z]/g, (letter) => letter.toUpperCase());
  if (!compact) {
    setStatus("received-status", "");
    return false;
  }
  const refuse = (message) => {
    setStatus("received-status", message, true);
    return false;
  };
  const shape = codeShapeError(compact);
  if (shape) return refuse(text(shape));
  let checked;
  try {
    checked = await (await engine)("checkCode", compact);
  } catch ({ message }) {
    if (field.value !== typed) return false;
    return refuse(text(Object.hasOwn(PERSON_ERRORS, message) ? PERSON_ERRORS[message][0] : "vault.unexpected"));
  }
  // Changed while the engine was answering, or the vault was locked: the answer is about something else.
  if (field.value !== typed || !session) return false;
  if (checked.holder) return refuse(codeTaken(checked.holder));
  field.value = checked.code;
  setStatus("received-status", text("person.code_complete"));
  return true;
}

function codeChanged({ inputType }) {
  clearTimeout(codeTimer);
  setStatus("received-status", "");
  const pasted = inputType === "insertFromPaste" || inputType === "insertFromDrop";
  codeTimer = setTimeout(checkReceivedCode, pasted ? 0 : TYPING_PAUSE_MS);
}

async function submitReceivedCode(event) {
  event.preventDefault();
  if (!(await checkReceivedCode())) {
    if (!$("received-status").textContent) setStatus("received-status", text("person.not_code"), true);
    $("received-code").focus();
    return;
  }
  setStatus("received-status", text("person.code_wait"));
  let words;
  try {
    words = await askEngine($("person-screen"), "controlWords", $("received-code").value);
  } catch ({ message }) {
    showPersonError(message);
    return;
  }
  showControlWords("owner-words", words);
  showPersonStep("compare-step");
}

async function submitPerson(event) {
  event.preventDefault();
  if (refusedForLength($("details-step"), $("details-status"))) return;
  setStatus("details-status", text("person.add_wait"));
  let result;
  try {
    result = await askEngine($("person-screen"), "addBeneficiary", {
      firstName: $("person-first-name").value, lastName: $("person-last-name").value,
      code: $("received-code").value, entries: tickedEntries(),
    });
  } catch ({ message }) {
    showPersonError(message);
    return;
  }
  session.view = result.view;
  const { name } = result.view.beneficiaries.find(({ id }) => id === result.id);
  closePersonForm();
  markChanged();
  showSaveStatus(false, text("person.added", { name }));
}

function closePersonForm() {
  $("person-screen").hidden = true;
  clearPersonForm();
  showVault();
  $("vault-screen").querySelector("h1").focus();
}

// ---------- import of a CSV file ----------

/** The page of the user guide about CSV files. Written in every file for good, as the other links. */
const CSV_GUIDE = "https://40tude.github.io/kinlight/guide/en/prepare_csv.html";

const IMPORT_ERRORS = {
  csv_too_large: "import.too_large",
  csv_not_utf8: "import.not_utf8",
  csv_not_text: "import.not_text",
  csv_unclosed_quote: "import.unclosed_quote",
  csv_no_line: "import.no_line",
};

/** The fields a column can go to, with the key of their label. */
const IMPORT_FIELDS = [
  ["title", "import.field_title"], ["url", "entry.url"], ["login", "entry.login"], ["password", "entry.password"],
  ["notes", "entry.notes"], ["procedure", "entry.procedure_label"],
];

/** The file being imported: its name, first two lines and the columns chosen. Undefined outside an import. */
let csv;

/** The text of each reason why a line cannot be imported. */
const LEFT_OUT = { too_many_values: "import.too_many_values", too_long: "import.too_long", no_title: "import.no_title" };

const guideLink = () => el("p", {},
  el("a", { href: CSV_GUIDE, target: "_blank", rel: "noopener noreferrer" }, text("import.how")));

function chooseCsv() {
  if (refusedForOpenForm()) return;
  $("csv-file").click();
}

async function readCsv({ target }) {
  const file = target.files[0];
  target.value = ""; // Choosing the same file again must work.
  if (!file || !session) return;
  showSaveStatus(false, text("import.reading"));
  let read;
  try {
    await limitsKnown;
    // Refused before it is read: a huge file would freeze a phone.
    if (file.size > limits.csvBytes) throw new Error("csv_too_large");
    const bytes = new Uint8Array(await file.arrayBuffer());
    read = await askEngine($("vault-screen"), "readCsv", bytes);
  } catch ({ message, line }) {
    if (!session) return;
    const key = Object.hasOwn(IMPORT_ERRORS, message) ? IMPORT_ERRORS[message] : "vault.unexpected";
    showSaveStatus(true, text(key, { line: String(line) }), ...(key === "import.not_utf8" ? [guideLink()] : []));
    return;
  }
  if (!session) return;
  showSaveStatus(false);
  csv = { name: file.name, ...read, columns: { noNamesLine: false, ...read.columns, extra: [] }, visibleTo: [] };
  const top = el("h1", { tabIndex: -1 }, text("import.title"));
  $("import-top").replaceChildren(top, button(text("vault.lock"), askToLock));
  $("vault-screen").hidden = true;
  $("import-screen").hidden = false;
  showColumns();
}

function showImportStep(...parts) {
  $("import-body").replaceChildren(...parts);
  window.scrollTo(0, 0);
  $("import-top").querySelector("h1").focus();
}

/** Leaves nothing of the CSV file in the page. */
function clearImport() {
  csv = undefined;
  $("import-screen").hidden = true;
  $("import-top").replaceChildren();
  $("import-body").replaceChildren();
}

async function cancelImport() {
  clearImport();
  showVault();
  $("vault-screen").querySelector("h1").focus();
  try {
    await (await engine)("closeCsv");
  } catch {
    // The engine stopped: its memory is already gone.
  }
}

/** The first screen: which column goes to which field. */
function showColumns() {
  const { columns, first, second } = csv;
  const sample = columns.noNamesLine ? first : second ?? [];
  const nameOf = (index) => (!columns.noNamesLine && first[index]) || text("import.column", { number: index + 1 });
  const value = (index, secret) => {
    if (index === undefined) return "";
    const found = sample[index] ?? "";
    if (!found) return el("p", { className: "muted" }, `${text("import.first_value")} ${text("import.empty_value")}`);
    return el("div", { className: "first-line" }, el("p", { className: "muted" }, text("import.first_value")),
      secret ? passwordField(found) : el("p", { className: "value" }, found));
  };

  const fields = IMPORT_FIELDS.flatMap(([field, key]) => {
    const select = el("select", { id: `import-${field}` },
      el("option", { value: "" }, text("import.no_column")),
      ...first.map((_, index) => el("option", { value: String(index) }, nameOf(index))));
    select.value = columns[field] === undefined ? "" : String(columns[field]);
    select.addEventListener("change", () => {
      columns[field] = select.value === "" ? undefined : Number(select.value);
      columns.extra = columns.extra.filter((index) => index !== columns[field]);
      showColumns();
      $(`import-${field}`).focus();
    });
    return [el("label", { htmlFor: select.id }, text(key)), select, value(columns[field], field === "password")];
  });

  const namesLine = el("input", { id: "import-names-line", type: "checkbox", checked: !columns.noNamesLine });
  namesLine.addEventListener("change", () => {
    columns.noNamesLine = !namesLine.checked;
    showColumns();
    $("import-names-line").focus();
  });

  const used = new Set(IMPORT_FIELDS.map(([field]) => columns[field]));
  const others = first.map((_, index) => index).filter((index) => !used.has(index));
  const otherBoxes = others.map((index) => {
    const box = el("input", { type: "checkbox", checked: columns.extra.includes(index) });
    box.addEventListener("change", () => {
      columns.extra = columns.extra.filter((column) => column !== index).concat(box.checked ? index : []);
      columns.extra.sort((a, b) => a - b);
    });
    return el("label", { className: "check" }, box, " ", el("span", {}, nameOf(index)));
  });

  const ready = columns.title !== undefined || columns.url !== undefined;
  const preview = button(text("import.preview"), showPreview, "");
  preview.disabled = !ready;
  const status = el("p", { id: "import-status", className: "status muted" }, ready ? "" : text("import.preview_needs"));
  status.setAttribute("role", "status");

  showImportStep(
    el("p", {}, text("import.file", { name: csv.name })), guideLink(),
    el("label", { className: "check" }, namesLine, " ", el("span", {}, text("import.names_line"))),
    el("p", {}, text("import.columns_intro")), ...fields,
    ...(others.length ? [el("fieldset", {}, el("legend", {}, text("import.others")),
      el("p", { className: "muted" }, text("import.others_hint")), ...otherBoxes)] : []),
    status, el("div", { className: "actions" }, button(text("import.cancel"), cancelImport), preview));
}

/** The text of a line that cannot be imported. */
function leftOutText({ line, reason, field, found, max }) {
  const label = field && text(IMPORT_FIELDS.find(([name]) => name === field)[1]);
  // A line number is a name, not a quantity: no thousands separator.
  const values = { line: String(line), field: label, found, max };
  return text(LEFT_OUT[reason], values);
}

/** One entry of the preview, its content built when it is opened: a password shown before is hidden again. */
function previewRow(entry) {
  const summary = [entry.title, entry.url, entry.login].filter(Boolean).join("  |  ");
  const row = el("details", {}, el("summary", {}, summary));
  row.addEventListener("toggle", () => {
    while (row.children.length > 1) row.lastChild.remove();
    if (!row.open) return;
    row.append(...entryContent(entry));
    // Bring the opened row to the top of the box that scrolls, without moving the screen.
    const box = row.parentElement;
    box.scrollTop += row.getBoundingClientRect().top - box.getBoundingClientRect().top;
  });
  return row;
}

/** The second screen: what the import would do. Nothing is added before "Add". */
async function showPreview() {
  let plan;
  try {
    plan = await askEngine($("import-screen"), "previewCsv", csv.columns);
  } catch {
    setStatus("import-status", text("vault.unexpected"), true);
    return;
  }
  if (!csv) return;
  const { beneficiaries } = session.view;
  const { added, already, leftOut } = plan;
  const list = (items) => el("ul", {}, ...items.map((item) => el("li", {}, item)));
  const parts = [
    el("h2", {}, text("import.preview_title")),
    el("p", {}, text("import.lines", { count: plan.linesRead }), el("br", {}), text("import.to_add", { count: added.length }), el("br", {}),
      text(beneficiaries.length && already ? "import.already_seen" : "import.already", { count: already })),
  ];
  const twins = added.filter(({ hasTwin }) => hasTwin);
  if (twins.length) parts.push(el("p", { className: "warning" }, text("import.twins")), list(twins.map(({ title }) => title)));
  if (plan.columnsLeftOut.length) {
    const names = plan.columnsLeftOut.map((index) =>
      (!csv.columns.noNamesLine && csv.first[index]) || text("import.column", { number: index + 1 }));
    parts.push(el("p", {}, text("import.columns_left_out", { names: names.join(", ") })));
  }
  if (leftOut.length) {
    parts.push(el("p", { className: "warning" }, text("import.left_out", { count: leftOut.length })), list(leftOut.map(leftOutText)));
  }

  if (added.length) {
    const rows = added.map((entry) => ({ name: searchable(entry.title), node: previewRow(entry) }));
    const box = el("div", { className: "preview options" }, ...rows.map(({ node }) => node));
    parts.push(el("h3", {}, text("import.entries")));
    if (rows.length >= ENTRY_SEARCH_FROM) {
      parts.push(titleSearch("", (wanted) => {
        for (const { name, node } of rows) node.hidden = !name.includes(wanted);
      }));
    }
    parts.push(box);
  }

  const over = added.length > plan.freePlaces;
  if (over) {
    parts.push(el("p", { className: "error" },
      text("import.over_limit", { count: added.length, free: plan.freePlaces })));
  }

  // Ticks only matter when there is an entry to give.
  let choice;
  if (beneficiaries.length && added.length + already > 0 && !over) {
    const nobody = el("p", { className: "warning" }, text("import.who_nobody"));
    const note = () => {
      csv.visibleTo = choice.ticked();
      nobody.hidden = csv.visibleTo.length > 0 || added.length === 0;
    };
    const legend = added.length ? text("import.who", { count: added.length }) : text("import.who_none_new");
    choice = peopleChoice(legend, beneficiaries, csv.visibleTo, () => choice && note());
    note();
    parts.push(choice, el("p", { className: "muted" }, text("import.who_later")), nobody);
  } else csv.visibleTo = [];

  const add = button(added.length ? text("import.add", { count: added.length }) : text("import.finish"), () => addImported(plan), "");
  add.disabled = over;
  const status = el("p", { id: "import-status", className: "status" });
  status.setAttribute("role", "status");
  const wrong = el("p", { className: "wrong" }, el("strong", {}, text("import.wrong_title")), el("br", {}), text("import.wrong"));
  parts.push(wrong, status,
    el("div", { className: "actions" }, button(text("import.back"), showColumns), button(text("import.cancel"), cancelImport), add));
  showImportStep(...parts);
}

async function addImported({ linesRead, added, already, leftOut }) {
  const { visibleTo } = csv;
  setStatus("import-status", text("import.adding"));
  try {
    session.view = await askEngine($("import-screen"), "importCsv", { columns: csv.columns, visibleTo });
  } catch {
    setStatus("import-status", text("vault.unexpected"), true);
    return;
  }
  clearImport();
  const done = text("import.done", {
    lines: text("import.lines", { count: linesRead }), added: text("import.added", { count: added.length }), already,
  });
  const parts = [el("p", {}, done)];
  if (leftOut.length) parts.push(el("p", {}, text("import.done_left_out", { count: leftOut.length })));
  const twins = added.filter(({ hasTwin }) => hasTwin);
  if (twins.length) {
    parts.push(el("p", { className: "warning" }, text("import.twins")), el("ul", {}, ...twins.map(({ title }) => el("li", {}, title))));
  }
  parts.push(el("ol", {}, el("li", {}, text("import.then_save")), el("li", {}, text("import.then_delete"))));
  // Stays until the next save, whatever else is said meanwhile.
  session.imported = el("div", { id: "imported", className: "card save-status", tabIndex: -1 }, ...parts);
  showVault();
  if (added.length || (visibleTo.length && already)) markChanged();
  session.imported.focus();
  session.imported.scrollIntoView({ block: "center" });
}

// ---------- entries ----------

/** The fields of an entry that hold something, each under its label. */
function entryContent(entry) {
  const parts = [];
  const add = (key, value, content) => {
    if (value.trim()) parts.push(el("h3", {}, text(key)), content(value));
  };
  const plain = (value) => el("p", { className: "value" }, value);
  add("entry.url", entry.url, plain);
  add("entry.login", entry.login, plain);
  add("entry.password", entry.password, passwordField);
  add("entry.procedure", entry.procedure, stepList);
  add("entry.notes", entry.notes, plain);
  return parts;
}

function entryCard(entry) {
  const card = el("details", { className: "card" }, el("summary", {}, entry.title));
  card.dataset.id = entry.id;
  card.append(...entryContent(entry));
  if (!session.view.isOwner) return card;

  card.append(...visibleTo(entry.visibleTo, (person, box) => changeVisibility(entry, person, box)));
  const remove = button(text("entry.delete"), (asked) => askBefore(asked, {
    question: text("entry.delete_question", { title: entry.title }),
    confirm: text("entry.delete"), keep: text("entry.keep"), action: () => deleteEntry(entry),
  }));
  card.append(el("div", { className: "actions" }, button(text("entry.edit"), () => editEntry(entry)), remove));
  return card;
}

/** Returns one checkbox per beneficiary, or nothing when the vault has none. */
function visibleTo(ids, onChange = () => {}) {
  const { beneficiaries } = session.view;
  if (beneficiaries.length === 0) return [];
  return [peopleChoice(text("entry.visible_to"), beneficiaries, ids, onChange)];
}

async function changeVisibility(entry, beneficiary, box) {
  const visible = box.checked;
  markChanged();
  try {
    // Nothing is disabled here, to keep the focus on the box. The engine answers in order, so a
    // save asked just after includes this change.
    await (await engine)("setVisible", { entry: entry.id, beneficiary, visible });
    entry.visibleTo = entry.visibleTo.filter((id) => id !== beneficiary).concat(visible ? beneficiary : []);
  } catch {
    box.checked = !visible;
    if (session) showSaveStatus(true, text("vault.unexpected"));
  }
}

async function deleteEntry({ id }) {
  if (refusedForOpenForm()) return;
  try {
    session.view = await askEngine($("vault-screen"), "removeEntry", id);
  } catch {
    showSaveStatus(true, text("vault.unexpected"));
    return;
  }
  markChanged();
  showVault();
  $("vault-screen").querySelector("h1").focus();
}

// ---------- entry form ----------

const ENTRY_FIELDS = ["title", "url", "login", "password", "procedure", "notes"];

/** Identifier of the entry in the form, undefined for a new one. */
let editedId;
/** Content of the form when it was opened, to know whether something was typed. */
let untouchedForm;

function readEntryForm() {
  const content = Object.fromEntries(ENTRY_FIELDS.map((field) => [field, $(`entry-${field}`).value]));
  return { content, visibleTo: $("entry-visible").firstElementChild?.ticked() ?? [] };
}

/**
 * Tells whether a web address is well formed: an optional http:// or https://, then a host with at
 * least one dot, then an optional port and path. Nothing is fetched, the vault must work offline.
 */
const WEB_ADDRESS = /^(https?:\/\/)?[^\s/?#:.]+(\.[^\s/?#:.]+)+(:\d+)?([/?#]\S*)?$/i;

/** Warns, without blocking, when the address is not empty and not well formed (spec F-48). */
function checkAddress() {
  const address = $("entry-url").value.trim();
  const odd = address !== "" && !WEB_ADDRESS.test(address);
  $("entry-url-status").textContent = odd ? text("entry.url_warning") : "";
  $("entry-url-status").hidden = !odd;
}

const entryFormChanged = () => !$("entry-screen").hidden && JSON.stringify(readEntryForm()) !== untouchedForm;

/** Leaves no decrypted content in the hidden form. */
function clearEntryForm() {
  editedId = undefined;
  untouchedForm = undefined;
  for (const field of ENTRY_FIELDS) $(`entry-${field}`).value = "";
  $("entry-visible").replaceChildren();
  $("entry-top").replaceChildren();
  setStatus("entry-status", "");
  tooLongIn($("entry-form")); // Hides the counts of the emptied fields.
  checkAddress();
}

/** Opens the form of a new entry, unless the vault is full. */
function addEntry() {
  if (limits && session.view.entries.length >= limits.entries) {
    showSaveStatus(true, text("entry.too_many", { max: limits.entries }));
    return;
  }
  editEntry();
}

/** Shows the form of an entry, or an empty form. The vault screen is hidden, with its Save button. */
function editEntry(entry) {
  if (refusedForOpenForm()) return;
  clearEntryForm();
  editedId = entry?.id;
  for (const field of ENTRY_FIELDS) $(`entry-${field}`).value = entry?.[field] ?? "";
  $("entry-visible").replaceChildren(...visibleTo(entry?.visibleTo ?? []));
  tooLongIn($("entry-form")); // A vault saved with a higher limit.
  const title = el("h1", { tabIndex: -1 }, entry ? text("entry.edit_title") : text("entry.add_title"));
  $("entry-top").replaceChildren(title, button(text("vault.lock"), askToLock));
  $("entry-apply").textContent = entry ? text("entry.apply") : text("entry.add_this");
  untouchedForm = JSON.stringify(readEntryForm());
  checkAddress();
  $("vault-screen").hidden = true;
  $("entry-screen").hidden = false;
  window.scrollTo(0, 0);
  if (entry) title.focus();
  else $("entry-title").focus();
}

/** Goes back to the vault, on the entry that was edited or added when there is one. */
function closeEntryForm(id = editedId, { open = true } = {}) {
  $("entry-screen").hidden = true;
  clearEntryForm();
  showVault();
  if (id) showEntry(id, { open });
  else $("vault-screen").querySelector("h1").focus();
}

async function submitEntry(event) {
  event.preventDefault();
  if (!entryFormChanged() && editedId) return closeEntryForm();
  if (refusedForLength($("entry-form"), $("entry-status"))) return;
  let result;
  try {
    result = await askEngine($("entry-screen"), "putEntry", { id: editedId, ...readEntryForm() });
  } catch ({ message }) {
    const untitled = message === "missing_title";
    const known = { missing_title: "entry.missing_title", too_long: "limit.refused" };
    setStatus("entry-status", text(known[message] ?? "vault.unexpected"), true);
    if (untitled) $("entry-title").focus();
    return;
  }
  session.view = result.view;
  markChanged();
  // A new entry arrives closed: its owner has just typed what it holds.
  closeEntryForm(result.id, { open: Boolean(editedId) });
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

/**
 * Fills the footer of the first screen and shows it. A new vault has no owner and no file version yet.
 * A program version with a suffix, such as 0.1.0-alpha.8, is a test version: fake data only.
 */
function showAbout() {
  const { version } = $("about").dataset;
  $("test-version").textContent = version.includes("-") ? text("footer.test_version") : "";
  // The name in bold, wherever the sentence of the language puts it. It is added as text, never read as marks.
  const [before, after] = text("footer.vault_of", { name: "{name}" }).split("{name}");
  $("vault-owner").replaceChildren(...(vaultOwner ? [before, el("strong", {}, vaultOwner), after] : []));
  $("file-version").textContent = versionText(); // Empty without a vault.
  $("program-version").textContent = text("footer.program", { version });
  $("about").hidden = false;
  $("first-header").hidden = false;
  $("language-bar").hidden = Object.keys(LANGUAGES).length < 2;
}

/** Leaves the first screens, where alone the language can be changed. */
function hideAbout() {
  for (const id of ["about", "first-header"]) $(id).hidden = true;
}

/** Writes the first screen again in the language chosen. */
function changeLanguage({ target }) {
  language = target.value;
  tellLanguage();
  applyLanguage();
  if (!$("lock-screen").hidden) showLockScreen();
  else {
    setFlow("create");
    showStep("name-step");
  }
  target.focus();
}

/** The version is readable without a passphrase. A damaged vault may have none. */
function versionText() {
  try {
    const { version } = JSON.parse(vaultJson);
    return /^\d{8}_\d{6}$/.test(version) ? text("vault.version", { version }) : "";
  } catch {
    return "";
  }
}

// ---------- start ----------

$("language").append(...Object.keys(LANGUAGES).map((code) => el("option", { value: code }, LANGUAGES[code]["language.name"])));
$("language").value = language;
$("language").addEventListener("change", changeLanguage);
for (const id of ["passphrase", "copy", "hidden-passphrase"]) {
  $(`show-${id}`).addEventListener("change", (event) => setPassphraseVisible(id, event.target.checked));
}
$("name-step").addEventListener("submit", submitName);
clearOnceNamed($("name-status"), "create.missing_name", $("first-name"), $("last-name"));
clearOnceNamed($("details-status"), "person.missing_name", $("person-first-name"), $("person-last-name"));
$("invite-start").addEventListener("click", startInvitation);
$("prove-start").addEventListener("click", startProof);
$("show-code").addEventListener("click", () => showStep("code-step"));
for (const id of ["leave-passphrase", "leave-check", "leave-code", "leave-words"]) $(id).addEventListener("click", showLockScreen);
$("copy-code").addEventListener("click", copyCode);
$("received-step").addEventListener("submit", submitReceivedCode);
$("received-code").addEventListener("input", codeChanged);
for (const id of ["words-same", "same-room"]) $(id).addEventListener("click", () => showPersonStep("details-step"));
$("words-differ").addEventListener("click", () => showPersonStep("differ-step"));
$("compare-again").addEventListener("click", () => showPersonStep("compare-step"));
$("details-step").addEventListener("submit", submitPerson);
$("person-cancel").addEventListener("click", closePersonForm);
$("change-name").addEventListener("click", () => showStep("name-step"));
$("written").addEventListener("click", () => showStep("check-step"));
$("show-again").addEventListener("click", () => showStep("passphrase-step"));
$("check-step").addEventListener("submit", submitCopy);
$("save-again").addEventListener("click", () => download(createdFile));
$("unlock-form").addEventListener("submit", unlock);
for (const id of ["update-start", "unlock-other", "update-other"]) {
  $(id).addEventListener("click", () => $("update-file").click());
}
$("update-file").addEventListener("change", chooseOldFile);
$("csv-file").addEventListener("change", readCsv);
$("entry-form").addEventListener("submit", submitEntry);
$("entry-url").addEventListener("change", checkAddress);
clearOnceNamed($("entry-status"), "entry.missing_title", $("entry-title"));
$("entry-cancel").addEventListener("click", () => closeEntryForm());
$("hidden-form").addEventListener("submit", showHiddenVault);
for (const type of ACTIVITY) window.addEventListener(type, noteActivity, { capture: true, passive: true });
document.addEventListener("visibilitychange", checkIdle);
setInterval(checkIdle, IDLE_CHECK_MS);
// The browser shows its own message before it closes or reloads the page.
window.addEventListener("beforeunload", (event) => {
  if (hasUnsavedWork()) event.preventDefault();
});
if (HAS_NO_VAULT) {
  setFlow("create");
  showStep("name-step");
} else {
  showLockScreen();
}
