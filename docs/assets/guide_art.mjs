// Source of the drawings of the user guide: original flat figures, one palette for every page.
// Usage, from the root of the repository: node docs/assets/guide_art.mjs
// Writes website/assets/art/*.svg. Edit this file, never the SVG files.
import { mkdirSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const C = {
  blue: "#183b56", yellow: "#f5c842", paper: "#f5f2e9", ink: "#272727", green: "#6f9b86",
  coral: "#d9795d", skin: "#f2c9a5", skin2: "#c98f68", hair: "#33261f", hair2: "#7a4a2e",
  grey: "#c9c4b8", white: "#ffffff",
};

const rect = (x, y, w, h, fill, r = 0, more = "") => `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}" fill="${fill}"${more}/>`;
const circle = (cx, cy, r, fill, more = "") => `<circle cx="${cx}" cy="${cy}" r="${r}" fill="${fill}"${more}/>`;
const path = (d, fill = "none", stroke = "none", width = 0, more = "") =>
  `<path d="${d}" fill="${fill}" stroke="${stroke}" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round"${more}/>`;
const group = (x, y, scale, ...parts) => `<g transform="translate(${x} ${y}) scale(${scale})">${parts.join("")}</g>`;

/** A person seen from the waist up. (0, 0) is the middle of the chin; `look` turns the eyes, -1 left, 1 right. */
function person({ shirt, hair = C.hair, skin = C.skin, long = false, look = 0 }) {
  const back = long ? path("M-52 -62 C-62 -130 62 -130 52 -62 L60 18 C34 34 -34 34 -60 18 Z", hair) : "";
  const top = long
    ? path("M-44 -52 C-48 -112 48 -112 44 -52 C30 -76 4 -88 -6 -90 C-14 -74 -30 -62 -44 -52 Z", hair)
    : path("M-45 -50 C-56 -108 30 -120 46 -78 C50 -68 46 -56 44 -50 C38 -74 20 -78 0 -78 C-22 -78 -36 -72 -45 -50 Z", hair);
  const eye = (x) => circle(x + look * 5, -44, 4.5, C.ink);
  return [
    back,
    path("M-78 130 C-78 40 -50 10 0 10 C50 10 78 40 78 130 Z", shirt),
    rect(-13, -12, 26, 32, skin, 12),
    circle(0, -46, 44, skin),
    top,
    eye(-15), eye(15),
    circle(-26 + look * 4, -29, 7, C.coral, ' opacity=".35"'), circle(26 + look * 4, -29, 7, C.coral, ' opacity=".35"'),
    path(`M${-12 + look * 5} -26 q12 11 24 0`, "none", C.ink, 3.5),
  ].join("");
}

const hand = (x, y, skin = C.skin) => circle(x, y, 13, skin);
const arm = (d, shirt) => path(d, "none", shirt, 24);

/** A plant in its pot; (0, 0) is the bottom of the pot. */
const plant = () => [
  path("M0 -60 C-10 -120 -50 -130 -62 -170 C-24 -168 -2 -130 0 -60", C.green),
  path("M0 -60 C6 -130 40 -150 58 -186 C66 -140 40 -100 0 -60", C.green),
  path("M0 -60 C-16 -90 -52 -80 -74 -96 C-50 -112 -14 -104 0 -60", C.green),
  path("M-30 -64 L30 -64 L22 0 L-22 0 Z", C.coral),
].join("");

/** A vault file: a sheet with a folded corner and a padlock. (0, 0) is its middle. */
const file = (open = false) => [
  path("M-34 -46 H16 L34 -28 V46 H-34 Z", C.white, C.blue, 5),
  path("M16 -46 V-28 H34", "none", C.blue, 5),
  path(open ? "M-12 4 v-10 a12 12 0 0 1 24 -2" : "M-12 6 v-10 a12 12 0 0 1 24 0 v10", "none", C.blue, 6),
  rect(-19, 2, 38, 30, C.yellow, 6),
  circle(0, 15, 5, C.blue), rect(-2.5, 15, 5, 10, C.blue, 2),
].join("");

const laptop = (content) => [
  rect(-90, -112, 180, 112, C.blue, 10),
  rect(-80, -102, 160, 92, C.paper, 4),
  content,
  path("M-112 0 H112 L104 14 H-104 Z", C.grey),
].join("");

const svg = (width, height, title, ...parts) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" role="img"><title>${title}</title>\n${parts.join("\n")}\n</svg>\n`;

const backdrop = (w, h) => [rect(0, 0, w, h, C.paper, 24)];

// ---------- home page ----------

const family = svg(800, 460, "A family around a table, looking at a laptop",
  ...backdrop(800, 460),
  // Window and lamp.
  rect(250, 40, 300, 230, C.white, 12), rect(396, 40, 8, 230, C.paper), rect(250, 150, 300, 8, C.paper),
  circle(490, 100, 30, C.yellow, ' opacity=".55"'),
  rect(398, 0, 4, 58, C.blue), path("M352 108 C352 44 448 44 448 108 Z", C.yellow),
  group(70, 380, 1.1, plant()), group(745, 380, 0.85, plant()),
  group(195, 250, 1.15, person({ shirt: C.blue, look: 1 })),
  group(610, 250, 1.15, person({ shirt: C.coral, long: true, hair: C.hair2, look: -1 })),
  group(345, 300, 0.85, person({ shirt: C.green, skin: C.skin2, long: true })),
  // Table, then what lies on it.
  rect(60, 368, 680, 26, C.hair2, 10), rect(110, 394, 18, 66, C.hair2), rect(672, 394, 18, 66, C.hair2),
  group(455, 354, 0.9, laptop(group(0, -56, 0.72, file()))),
  group(238, 368, 1, rect(-40, -10, 80, 10, C.white, 3)),
  hand(262, 362), hand(560, 362),
  group(640, 368, 1, rect(-18, -34, 36, 34, C.yellow, 6), path("M18 -26 q18 8 0 18", "none", C.yellow, 6)),
);

const write = svg(400, 260, "A person writes in a notebook",
  ...backdrop(400, 260),
  group(130, 126, 0.95, person({ shirt: C.blue, look: 1 })),
  rect(30, 218, 340, 16, C.hair2, 7),
  // The notebook, with what matters in life: bank, phone, home.
  group(268, 150, 1,
    rect(-62, -86, 132, 152, C.white, 10, ` stroke="${C.blue}" stroke-width="5"`),
    path("M-40 -52 h22 M-40 -52 v-4 l11 -9 l11 9 v4 M-35 -52 v-6 M-23 -52 v-6", "none", C.blue, 4),
    rect(-38, -28, 16, 28, "none", 4, ` stroke="${C.blue}" stroke-width="4"`),
    path("M-42 36 v-18 l13 -11 l13 11 v18 z", "none", C.blue, 4),
    path("M-4 -54 h52 M-4 -14 h52 M-4 26 h52", "none", C.grey, 8),
  ),
  group(200, 204, 1, hand(0, 0), path("M4 -6 L40 -46", "none", C.yellow, 10), path("M2 -4 l3 -3", "none", C.ink, 6)),
);

const send = svg(400, 260, "One file goes from a person to another",
  ...backdrop(400, 260),
  group(76, 156, 0.82, person({ shirt: C.blue, look: 1 })),
  group(324, 156, 0.82, person({ shirt: C.coral, long: true, hair: C.hair2, look: -1 })),
  path("M112 86 Q200 10 284 82", "none", C.green, 7, ' stroke-dasharray="1 18"'),
  path("M270 64 L292 90 L258 90 Z", C.green),
  group(198, 108, 1.05, file()),
);

const open = svg(400, 260, "The day it matters, the person opens the file",
  ...backdrop(400, 260),
  group(112, 130, 0.92, person({ shirt: C.coral, long: true, hair: C.hair2, look: 1 })),
  rect(30, 218, 340, 16, C.hair2, 7),
  group(268, 204, 1.05, laptop(group(0, -56, 0.72, file(true)))),
  circle(348, 74, 28, C.green), path("M334 74 l10 11 l18 -21", "none", C.white, 7),
  hand(178, 210),
);

// ---------- owner page ----------

const icon = {
  bank: path("M-20 -4 L0 -20 L20 -4 Z M-14 2 v14 M0 2 v14 M14 2 v14 M-20 20 h40", "none", C.blue, 5),
  phone: rect(-12, -20, 24, 40, "none", 6, ` stroke="${C.blue}" stroke-width="5"`) + circle(0, 12, 2.5, C.blue),
  mail: rect(-22, -15, 44, 30, "none", 5, ` stroke="${C.blue}" stroke-width="5"`) + path("M-20 -11 L0 4 L20 -11", "none", C.blue, 5),
};

const bubble = (x, y, content) => group(x, y, 1, circle(0, 0, 36, C.white, ` stroke="${C.yellow}" stroke-width="6"`), content);

const list = svg(400, 260, "A person thinks of their bank, phone and email accounts",
  ...backdrop(400, 260),
  group(120, 140, 0.95, person({ shirt: C.blue, look: 1 })),
  bubble(232, 72, icon.bank), bubble(322, 112, icon.phone), bubble(252, 180, icon.mail),
);

/** Six blank lines with their number: never a real word in a drawing. */
const six = (x, y) => group(x, y, 1, ...[0, 1, 2, 3, 4, 5].map((i) =>
  circle(0, i * 28, 9, C.blue) + rect(18, i * 28 - 6, 70, 12, C.grey, 6)));

const words = svg(400, 260, "A person writes 6 words on paper",
  ...backdrop(400, 260),
  group(105, 140, 0.95, person({ shirt: C.blue, look: 1 })),
  rect(222, 30, 140, 200, C.white, 10, ` stroke="${C.blue}" stroke-width="5"`),
  six(246, 60),
  group(196, 196, 1, hand(0, 0), path("M4 -6 L38 -34", "none", C.yellow, 10)),
);

const secret = svg(400, 260, "Never send your 6 words",
  ...backdrop(400, 260),
  rect(130, 30, 140, 200, C.white, 10, ` stroke="${C.blue}" stroke-width="5"`),
  six(154, 60),
  path("M90 40 L310 220 M310 40 L90 220", "none", "#b00020", 16),
);

const card = (x, y, content) => group(x, y, 1, rect(-52, -16, 104, 32, C.white, 8), group(-32, 0, 0.55, content), rect(-12, -5, 52, 10, C.grey, 5));

const entries = svg(400, 260, "A person fills in the vault on a computer",
  ...backdrop(400, 260),
  group(84, 140, 0.9, person({ shirt: C.blue, look: 1 })),
  rect(30, 218, 340, 16, C.hair2, 7),
  rect(168, 40, 200, 160, C.blue, 12), rect(178, 50, 180, 140, C.paper, 6),
  card(268, 76, icon.bank), card(268, 118, icon.phone), card(268, 160, icon.mail),
  path("M150 218 H386 L378 204 H158 Z", C.grey),
  hand(166, 210),
);

const invite = svg(400, 260, "The owner sends the vault file by email",
  ...backdrop(400, 260),
  group(76, 156, 0.82, person({ shirt: C.blue, look: 1 })),
  group(324, 156, 0.82, person({ shirt: C.coral, long: true, hair: C.hair2, look: -1 })),
  // The vault file half out of an envelope, on its way.
  group(200, 64, 0.8, file()),
  rect(146, 92, 108, 72, C.white, 8, ` stroke="${C.blue}" stroke-width="5"`),
  path("M148 96 L200 134 L252 96", "none", C.blue, 5),
  path("M150 198 H236", "none", C.green, 9), path("M230 180 L258 198 L230 216 Z", C.green),
);

const id_check = svg(400, 260, "Two people compare 4 words by phone",
  ...backdrop(400, 260),
  group(76, 158, 0.82, person({ shirt: C.blue, look: 1 })),
  group(324, 158, 0.82, person({ shirt: C.coral, long: true, hair: C.hair2, look: -1 })),
  rect(112, 104, 20, 40, C.ink, 6), rect(268, 104, 20, 40, C.ink, 6),
  hand(122, 148), hand(278, 148),
  rect(120, 22, 160, 66, C.white, 16), path("M250 86 L272 104 L268 80 Z", C.white),
  ...[[132, 34], [204, 34], [132, 60], [204, 60]].map(([x, y]) => rect(x, y, 64, 18, C.blue, 9)),
);

const save = svg(400, 260, "A new file replaces the old one",
  ...backdrop(400, 260),
  group(100, 130, 1.35, file()),
  path("M52 190 L148 70", "none", C.grey, 12),
  path("M180 130 H228", "none", C.green, 10), path("M222 112 L248 130 L222 148 Z", C.green),
  group(310, 130, 1.55, file()),
  circle(362, 62, 24, C.yellow), path("M362 49 v26 M349 62 h26", "none", C.blue, 7),
);

const later = svg(400, 260, "A calendar: come back every 6 months",
  ...backdrop(400, 260),
  rect(110, 50, 180, 170, C.white, 14, ` stroke="${C.blue}" stroke-width="6"`),
  path("M110 92 H290", "none", C.blue, 6), path("M150 34 v32 M250 34 v32", "none", C.blue, 10),
  path("M166 158 a34 34 0 0 1 62 -18 M234 152 a34 34 0 0 1 -62 18", "none", C.green, 10),
  path("M232 120 v24 h-24 M168 190 v-24 h24", "none", C.green, 8),
);

const tick = (x, y) => circle(x, y, 22, C.green) + path(`M${x - 11} ${y} l8 9 l15 -17`, "none", C.white, 6);

const devices = svg(400, 260, "A computer or an Android phone",
  ...backdrop(400, 260),
  group(150, 186, 1.15, laptop(group(0, -56, 0.72, file()))),
  rect(298, 76, 70, 126, C.blue, 14), rect(306, 90, 54, 98, C.paper, 4), group(333, 139, 0.55, file()),
  tick(150, 228), tick(333, 228),
);

const start = svg(400, 260, "A person tries with one made-up entry",
  ...backdrop(400, 260),
  group(112, 140, 0.95, person({ shirt: C.blue, look: 1 })),
  // One single card: a Wi-Fi sign and a hidden password.
  rect(216, 66, 156, 128, C.white, 14, ` stroke="${C.yellow}" stroke-width="6"`),
  path("M264 106 q30 -28 60 0 M276 119 q18 -17 36 0", "none", C.blue, 7), circle(294, 133, 6, C.blue),
  ...[0, 1, 2, 3, 4].map((i) => circle(258 + i * 18, 166, 6, C.blue)),
  hand(214, 180),
  // Again, as often as wanted.
  circle(360, 58, 30, C.green), path("M346 58 a14 14 0 1 0 5 -11 M350 36 v12 h12", "none", C.white, 6),
);

/** A question mark in a bubble. */
const ask = (x, y, scale) => group(x, y, scale,
  circle(0, 0, 36, C.white, ` stroke="${C.yellow}" stroke-width="6"`),
  path("M-12 -10 c0 -18 26 -18 26 -2 c0 11 -13 10 -13 23", "none", C.blue, 7), circle(1, 21, 5, C.blue),
);

const questions = svg(400, 260, "Two people with questions",
  ...backdrop(400, 260),
  group(100, 156, 0.82, person({ shirt: C.blue, look: 1 })),
  group(300, 156, 0.82, person({ shirt: C.coral, long: true, hair: C.hair2, look: -1 })),
  ask(200, 76, 1.2), ask(188, 180, 0.7), ask(232, 144, 0.5),
);

// ---------- page about CSV files ----------

/** A table: a sheet with a header and 3 columns of blank cells. (0, 0) is its middle. */
const table = () => [
  rect(-56, -68, 112, 136, C.white, 8, ` stroke="${C.blue}" stroke-width="5"`),
  rect(-46, -58, 92, 16, C.yellow, 4),
  ...[0, 1, 2, 3].flatMap((row) => [0, 1, 2].map((column) => rect(-46 + column * 32, -30 + row * 22, 28, 10, C.grey, 5))),
].join("");

const arrow = (x, y) => path(`M${x} ${y} h40`, "none", C.green, 10) + path(`M${x + 36} ${y - 18} L${x + 62} ${y} L${x + 36} ${y + 18} Z`, C.green);

const table_in = svg(400, 260, "A table of accounts goes into the vault",
  ...backdrop(400, 260),
  group(106, 130, 1.1, table()),
  arrow(184, 130),
  group(312, 130, 1.55, file()),
);

const clear = svg(400, 260, "Anyone who opens the table can read it",
  ...backdrop(400, 260),
  group(286, 130, 1.25, table()),
  group(100, 140, 0.92, person({ shirt: C.green, skin: C.skin2, hair: C.hair2, look: 1 })),
  // What this stranger sees.
  path("M150 84 L206 66 M154 104 L206 108 M150 124 L206 150", "none", "#b00020", 6, ' stroke-dasharray="1 14"'),
);

const check = svg(400, 260, "A person reads the preview before adding anything",
  ...backdrop(400, 260),
  group(84, 140, 0.9, person({ shirt: C.blue, look: 1 })),
  rect(30, 218, 340, 16, C.hair2, 7),
  rect(168, 40, 200, 160, C.blue, 12), rect(178, 50, 180, 140, C.paper, 6),
  group(268, 120, 0.9, table()),
  path("M150 218 H386 L378 204 H158 Z", C.grey),
  // A magnifying glass.
  circle(318, 140, 32, "none", ` stroke="${C.yellow}" stroke-width="10"`), path("M342 165 L372 196", "none", C.yellow, 14),
  hand(166, 210),
);

const trash = svg(400, 260, "The table goes to the trash, and the trash is emptied",
  ...backdrop(400, 260),
  group(96, 120, 0.95, table()),
  arrow(166, 130),
  // The bin and its lid.
  path("M262 96 H350 L338 214 H274 Z", C.coral),
  rect(252, 80, 108, 14, C.blue, 6), rect(288, 66, 36, 14, "none", 5, ` stroke="${C.blue}" stroke-width="6"`),
  path("M288 116 v76 M306 116 v76 M324 116 v76", "none", C.white, 6),
  tick(352, 214),
);

// ---------- page about what may come next ----------

/** A step on the way: a pole and its flag. (0, 0) is the foot of the pole. */
const flag = (x, y, scale, fill) => group(x, y, scale, path("M0 0 V-58", "none", C.blue, 6), path("M2 -58 L40 -45 L2 -32 Z", fill));

const ahead = svg(400, 260, "A person looks at the road ahead",
  ...backdrop(400, 260),
  // The road goes away, so its steps get smaller. No date and no number on them.
  path("M150 236 C300 232 200 150 300 130 C350 118 330 92 366 80", "none", C.grey, 16),
  flag(214, 208, 1.05, C.coral), flag(284, 134, 0.82, C.yellow), flag(356, 84, 0.6, C.green),
  group(88, 140, 0.95, person({ shirt: C.blue, look: 1 })),
);

const sheets = svg(400, 260, "A person reads a quick sheet of questions",
  ...backdrop(400, 260),
  group(100, 140, 0.95, person({ shirt: C.coral, long: true, hair: C.hair2, look: 1 })),
  // The sheet: a title, then boxes beside blank lines.
  rect(206, 30, 150, 200, C.white, 10, ` stroke="${C.blue}" stroke-width="5"`),
  rect(226, 50, 110, 16, C.yellow, 6),
  ...[0, 1, 2, 3].flatMap((i) => [
    rect(226, 90 + i * 34, 18, 18, "none", 4, ` stroke="${C.blue}" stroke-width="4"`),
    rect(256, 93 + i * 34, 80, 12, C.grey, 6),
  ]),
  path("M229 98 l6 7 l12 -14", "none", C.green, 6), path("M229 132 l6 7 l12 -14", "none", C.green, 6),
  hand(198, 196),
  ask(182, 66, 0.8),
);

// ---------- page about good practices ----------

const habits = svg(400, 260, "A person ticks a list of good habits",
  ...backdrop(400, 260),
  group(112, 140, 0.95, person({ shirt: C.green, skin: C.skin2, long: true, look: 1 })),
  rect(212, 36, 148, 196, C.white, 10, ` stroke="${C.blue}" stroke-width="5"`),
  rect(256, 24, 60, 24, C.yellow, 8),
  ...[0, 1, 2, 3].flatMap((i) => [
    rect(232, 72 + i * 38, 20, 20, "none", 4, ` stroke="${C.blue}" stroke-width="4"`),
    rect(264, 76 + i * 38, 76, 12, C.grey, 6),
  ]),
  ...[0, 1, 2].map((i) => path(`M235 ${81 + i * 38} l6 7 l13 -15`, "none", C.green, 6)),
  hand(206, 200, C.skin2), path("M210 194 L232 196", "none", C.yellow, 10),
);

// ---------- 360 degree tour: one drawing per family of assistants ----------

/** A key; (0, 0) is the middle of its ring. */
const key = (x, y, angle, fill) => `<g transform="translate(${x} ${y}) rotate(${angle})">${[
  circle(0, 0, 24, "none", ` stroke="${fill}" stroke-width="12"`),
  path("M24 0 H112 M86 0 V22 M106 0 V18", "none", fill, 12),
].join("")}</g>`;

const family_keys = svg(400, 260, "A bunch of keys",
  ...backdrop(400, 260),
  circle(150, 86, 40, "none", ` stroke="${C.grey}" stroke-width="9"`),
  key(178, 124, 8, C.yellow), key(166, 140, 42, C.blue), key(142, 148, 82, C.coral),
);

const family_digital = svg(400, 260, "Photos and messages",
  ...backdrop(400, 260),
  rect(60, 76, 150, 116, C.white, 10, ` stroke="${C.blue}" stroke-width="5" transform="rotate(-10 135 134)"`),
  rect(88, 62, 160, 124, C.white, 10, ` stroke="${C.blue}" stroke-width="5"`),
  circle(212, 94, 15, C.yellow), path("M100 172 L148 108 L180 148 L198 128 L236 172 Z", C.green),
  rect(236, 132, 120, 62, C.blue, 18), path("M330 190 L346 218 L304 192 Z", C.blue),
  ...[0, 1, 2].map((i) => circle(268 + i * 28, 163, 7, C.white)),
);

const family_money = svg(400, 260, "A bank card and a bill on a screen",
  ...backdrop(400, 260),
  rect(150, 34, 200, 164, C.blue, 12), rect(160, 44, 180, 144, C.white, 6),
  rect(178, 62, 90, 14, C.yellow, 6),
  ...[0, 1, 2].map((i) => rect(178, 94 + i * 24, 100, 10, C.grey, 5) + rect(296, 94 + i * 24, 28, 10, C.grey, 5)),
  path("M230 198 h40 l8 24 h-56 Z", C.grey),
  rect(46, 122, 148, 94, C.coral, 12), rect(46, 140, 148, 18, C.ink), rect(62, 176, 30, 22, C.yellow, 5),
  rect(104, 190, 72, 8, C.white, 4),
);

const family_home = svg(400, 260, "A house with its Wi-Fi",
  ...backdrop(400, 260),
  path("M112 128 L200 52 L288 128 V220 H112 Z", C.white, C.blue, 6),
  path("M92 140 L200 46 L308 140", "none", C.coral, 14),
  path("M164 156 q36 -32 72 0 M180 174 q20 -18 40 0", "none", C.blue, 8), circle(200, 192, 7, C.blue),
  group(70, 220, 0.55, plant()), group(336, 220, 0.55, plant()),
);

const out = fileURLToPath(new URL("../../website/assets/art/", import.meta.url));
mkdirSync(out, { recursive: true });
for (const [name, content] of Object.entries({ family, write, send, open, list, words, secret, entries, invite, "id-check": id_check, save, later, devices, start, questions, "table-in": table_in, clear, check, trash, ahead, sheets, habits, "family-keys": family_keys, "family-digital": family_digital, "family-money": family_money, "family-home": family_home })) writeFileSync(`${out}${name}.svg`, content);
