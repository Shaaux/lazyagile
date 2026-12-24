#!/usr/bin/env node
// Draws the views in workspace.dsl as SVG files in diagrams/.
//
// Usage: node draw.mjs [--check]
//   --check  draw nothing, fail if a picture is missing or out of date
//
// Structurizr runs in Docker. To use a downloaded structurizr-playwright.war
// with Java 21 instead, set STRUCTURIZR_WAR to its path.
//
// Structurizr draws light and dark separately. This script puts both in one
// file, so a picture follows the reader's theme on GitHub and in Obsidian.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const PICTURES = join(HERE, "diagrams");
const IMAGE = "structurizr/structurizr:2026.10.26-playwright@sha256:77dc0c529d9bdf46a19da044d6a4f430369b8d85bf9142c1cfc3ed536de262c1";
const BACKGROUND = { light: "#fdfcf7", dark: "#1d1c19" };
// Structurizr's own background, also behind every label. It can't be changed in the workspace.
const DEFAULT_BACKGROUND = { light: /#ffffff|rgb\(255, 255, 255\)/g, dark: /#111111|rgb\(17, 17, 17\)/g };

function run(command, args) {
  const result = spawnSync(command, args, { encoding: "utf8" });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`${command} failed:\n${result.stdout}${result.stderr}`);
}

function exportViews(mode, folder) {
  const options = (workspace, output) => ["export", "-format", "svg", "-mode", mode, "-workspace", workspace, "-output", output];
  if (process.env.STRUCTURIZR_WAR) {
    run("java", ["-jar", process.env.STRUCTURIZR_WAR, ...options(join(HERE, "workspace.dsl"), folder)]);
    return;
  }
  const user = `${process.getuid()}:${process.getgid()}`;
  const mounts = ["-v", `${HERE}:/model:ro`, "-v", `${folder}:/pictures`];
  run("docker", ["run", "--rm", "--user", user, ...mounts, IMAGE, ...options("/model/workspace.dsl", "/pictures")]);
}

// Structurizr numbers its ids differently on every run. Counting them again
// keeps a picture the same until the model changes.
function renumberIds(svg, prefix) {
  const names = new Map([...svg.matchAll(/ id="([^"]+)"/g)].map(([, id], index) => [id, `${prefix}${index}`]));
  return svg
    .replace(/ id="([^"]+)"/g, (_, id) => ` id="${names.get(id)}"`)
    .replace(/url\(#([^)]+)\)/g, (whole, id) => (names.has(id) ? `url(#${names.get(id)})` : whole))
    .replace(/href="#([^"]+)"/g, (whole, id) => (names.has(id) ? `href="#${names.get(id)}"` : whole));
}

function innerPart(svg, mode) {
  const inner = svg.replace(/^[\s\S]*?<svg[^>]*>/, "").replace(/<\/svg>\s*$/, "").replace(/<!--[\s\S]*?-->/g, "").replace(DEFAULT_BACKGROUND[mode], BACKGROUND[mode]);
  return `<g class="${mode}">${renumberIds(inner, mode[0])}</g>`;
}

function combine(light, dark) {
  const viewBox = light.match(/viewBox="([^"]+)"/)[1];
  const [, , width, height] = viewBox.split(" ");
  const style =
    `svg{background:${BACKGROUND.light}}.dark{display:none}` +
    `@media (prefers-color-scheme:dark){svg{background:${BACKGROUND.dark}}.dark{display:inline}.light{display:none}}`;
  return (
    `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="${viewBox}" width="${width}" height="${height}">` +
    `<style>${style}</style>${innerPart(light, "light")}${innerPart(dark, "dark")}</svg>\n`
  );
}

function drawAll(folder) {
  const folders = Object.fromEntries(["light", "dark"].map((mode) => [mode, join(folder, mode)]));
  for (const [mode, target] of Object.entries(folders)) {
    mkdirSync(target);
    exportViews(mode, target);
  }
  const names = readdirSync(folders.light).filter((name) => name.endsWith(".svg") && !name.endsWith("-key.svg"));
  if (names.length === 0) throw new Error("Structurizr drew nothing.");
  const read = (mode, name) => readFileSync(join(folders[mode], name), "utf8");
  return new Map(names.map((name) => [name, combine(read("light", name), read("dark", name))]));
}

function findOutdated(pictures) {
  const present = existsSync(PICTURES) ? readdirSync(PICTURES).filter((name) => name.endsWith(".svg")) : [];
  const changed = [...pictures].filter(([name, svg]) => !present.includes(name) || readFileSync(join(PICTURES, name), "utf8") !== svg);
  return [...changed.map(([name]) => name), ...present.filter((name) => !pictures.has(name))];
}

const folder = mkdtempSync(join(tmpdir(), "c4-"));
try {
  const pictures = drawAll(folder);
  const outdated = findOutdated(pictures);
  if (process.argv.includes("--check")) {
    for (const name of outdated) console.error(`out of date: diagrams/${name}`);
    process.exitCode = outdated.length > 0 ? 1 : 0;
  } else {
    mkdirSync(PICTURES, { recursive: true });
    for (const name of outdated) {
      if (pictures.has(name)) writeFileSync(join(PICTURES, name), pictures.get(name));
      else rmSync(join(PICTURES, name));
      console.log(`${pictures.has(name) ? "drew" : "removed"} diagrams/${name}`);
    }
  }
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
} finally {
  rmSync(folder, { recursive: true });
}
