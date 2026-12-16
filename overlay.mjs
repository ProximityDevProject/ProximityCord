import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import assert from "node:assert/strict";

const original = path => execFileSync("git", ["show", "HEAD:" + path], { encoding: "utf8" });
const theme = "src/main/themes/index.ts";
const upstream = original(theme);
const wasm = readFileSync("../wasm32-unknown-unknown/release/proximitycord.wasm");
const port = upstream.slice(0, upstream.indexOf("const splitRegex"))
    + upstream.slice(upstream.indexOf("export interface"), upstream.indexOf("function makeHeader"))
    + upstream.slice(upstream.indexOf("export function stripBOM"), upstream.indexOf("export function getThemeInfo"))
    + readFileSync("../../bridge.ts","utf8").replace("WASM_BASE64", wasm.toString("base64"));
const load = source => import("data:text/javascript;base64," + Buffer.from(stripTypeScriptTypes(source)).toString("base64"));
const reference = await load(upstream);
const rust = await load(port);
const css = readFileSync("../../ProximityCord.theme.css","utf8");
const cases = ["", "body {}", css, "\uFEFF"+css.replaceAll("\n","\r\n"), "/** @name Eclipse */",
    "/**\n * @name Затмение 🌑\n * @author One\n * @author Two\n * @description a\\nb\n * \\@star\n */",
    "/**\n * @license MIT\n * @website https://example.com\n * @invite foo\n * @source repo\n */"];
for (const sample of cases) {
    const run = m => JSON.parse(JSON.stringify(m.getThemeInfo(m.stripBOM(sample), "夜.theme.CSS")));
    assert.deepEqual(run(rust), run(reference));
}
console.log(cases.length, "theme comparisons passed");
writeFileSync(theme, port);
const settings = "src/plugins/_core/settings.tsx";
const icon = readFileSync("../../assets/menu.png").toString("base64");
writeFileSync(settings, original(settings).replaceAll('"Vencord"', '"ProximityCord"')
    .replaceAll('"Vencord Settings"', '"ProximityCord Settings"')
    .replace("Icon: MainSettingsIcon", 'Icon: () => <img width={20} height={20} alt="" style={{ borderRadius: 5 }} src="data:image/png;base64,' + icon + '" />'));
const plugins = [
    ["Eclipse", "Black panels and silver controls for dark mode.", css],
    ...[
        ["ReadingColumn", "Limit long messages to a comfortable reading width."],
        ["QuietMotion", "Reduce transitions and animated effects in chat."],
        ["CodeWrap", "Wrap long code lines in chat."],
        ["FocusLinks", "Underline links in chat for easier scanning."]
    ].map(([name, description]) => [name, description, readFileSync("../../styles/" + name + ".css", "utf8")])
];
for (const [name, description, style] of plugins) {
    const dir = "src/userplugins/" + name;
    mkdirSync(dir, {recursive:true});
    writeFileSync(dir + "/style.css", style);
    writeFileSync(dir + "/index.ts", `// SPDX-License-Identifier: GPL-3.0-or-later
import definePlugin from "@utils/types";
import managedStyle from "./style.css?managed";

export default definePlugin({
    name: "${name}",
    description: "${description}",
    authors: [{ name: "ProximityDevProject", id: 0n }],
    enabledByDefault: ${name === "Eclipse"},
    managedStyle
});
`);
}
