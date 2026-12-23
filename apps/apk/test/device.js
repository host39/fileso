// Installs the app on the one connected phone or emulator, uses it, and looks at the files after
// each step: `node test/device.js <apk>`. Only a debug build lets this reach its page.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { createServer } from "node:http";
import path from "node:path";
import { _android } from "playwright-core";

const APP = "com.host39.fileso";
const FOLDER = "/sdcard/Documents/Fileso Test";
const DOWNLOADED = "/sdcard/Download/slow.bin";
const SLOW_BYTES = 4_000_000;
const SLOW_PARTS = 80;
const PASSWORD = "pass word";
const SCREENSHOTS = path.join(import.meta.dirname, "screenshots");
const PIXEL =
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

const adb = (...args) => execFileSync("adb", args, { encoding: "utf8", timeout: 60_000 });
const shell = (command) => adb("shell", command).trim();
const read = (file) => shell(`cat '${file}'`);
const exists = (file) => shell(`[ -e '${file}' ] && echo yes || true`) === "yes";
const inFront = () => shell("dumpsys activity activities | grep topResumedActivity || true");
const pressBack = () => shell("input keyevent KEYCODE_BACK");
const staysActive = () => shell(`dumpsys activity services ${APP}`).includes("BackgroundService");

async function until(check, what) {
  for (let left = 60; left > 0; left -= 1) {
    if (await check()) return;
    await new Promise((resolve) => setTimeout(resolve, 250));
  }
  assert.fail(`Never happened: ${what}`);
}

/** A WebDAV server with one file, which takes eight seconds to arrive. */
const server = createServer((request, response) => {
  const pair = Buffer.from(`tester:${PASSWORD}`).toString("base64");
  if (request.headers.authorization !== `Basic ${pair}`) {
    response.writeHead(401).end();
    return;
  }
  if (request.method === "PROPFIND") {
    const file = `<response><href>/slow.bin</href><propstat><prop><resourcetype/>
      <getcontentlength>${SLOW_BYTES}</getcontentlength><getetag>"1"</getetag></prop></propstat></response>`;
    const folder =
      "<response><href>/</href><propstat><prop><resourcetype><collection/></resourcetype></prop></propstat></response>";
    const listed = request.headers.depth === "1" ? folder + file : folder;
    const found = request.url === "/" ? listed : file;
    response.writeHead(207, { "content-type": "application/xml" });
    response.end(`<multistatus xmlns="DAV:">${found}</multistatus>`);
    return;
  }
  response.writeHead(200, { "content-length": SLOW_BYTES });
  let left = SLOW_PARTS;
  const timer = setInterval(() => {
    response.write(Buffer.alloc(SLOW_BYTES / SLOW_PARTS, left));
    left -= 1;
    if (left > 0) return;
    clearInterval(timer);
    response.end();
  }, 100);
  response.on("close", () => clearInterval(timer));
});
await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));

const [apk] = process.argv.slice(2);
mkdirSync(SCREENSHOTS, { recursive: true });
adb("install", "-r", apk);
shell(`pm clear ${APP}`);
shell(`appops set --uid ${APP} MANAGE_EXTERNAL_STORAGE default`);
// Its question would cover the page.
shell(`pm grant ${APP} android.permission.POST_NOTIFICATIONS || true`);
shell(`rm -rf '${FOLDER}' ${DOWNLOADED}; mkdir -p '${FOLDER}/Target' '${FOLDER}/Folder/Inner'`);
shell(`echo hello > '${FOLDER}/note.txt'; echo deep > '${FOLDER}/Folder/Inner/deep.txt'`);
shell(`echo ${PIXEL} | base64 -d > '${FOLDER}/pixel.png'`);

let device;
let page;

/** Attaching to a web view sometimes never finishes, so this starts over when it takes long. */
async function connect() {
  for (let left = 3; left > 0; left -= 1) {
    shell(`am start -W -n ${APP}/.MainActivity`);
    [device] = await _android.devices({ omitDriverInstall: true });
    assert.ok(device, "No phone is connected.");
    const attached = device
      .webView({ pkg: APP }, { timeout: 30_000 })
      .then((view) => view.page())
      .catch(() => null);
    const late = new Promise((resolve) => setTimeout(resolve, 30_000, null));
    page = await Promise.race([attached, late]);
    if (page) return page.setDefaultTimeout(20_000);
    process.stdout.write("Could not attach to the app. Starting it again.\n");
    await device.close();
    shell(`am force-stop ${APP}`);
  }
  assert.fail("Could not attach to the app.");
}

/** An app that is still opening can miss the button, or ask something first. */
async function returnToApp() {
  for (let left = 5; left > 0; left -= 1) {
    pressBack();
    await new Promise((resolve) => setTimeout(resolve, 3000));
    if (inFront().includes(`${APP}/.MainActivity`)) return;
  }
  assert.fail("Never happened: back in the app");
}

const button = (name) => page.getByRole("button", { name, exact: true });
const row = (name) => page.getByRole("listitem").filter({ hasText: name });
const open = (name) => row(name).getByRole("button").first().click();
const tab = (name) =>
  page.getByRole("navigation", { name: "Fileso" }).getByRole("link", { name, exact: true });
/** The first one is selected from its menu, and brings a box for each of the others. */
const select = async (name) => {
  const box = page.getByRole("checkbox", { name: `Select ${name}`, exact: true });
  if (await box.isVisible()) return box.check();
  await button(`Actions for ${name}`).click();
  await button("Select").click();
  await box.waitFor();
};
const more = async (name) => {
  await button("More Options").click();
  await button(name).click();
};

const steps = {
  "asks for access first": async () => {
    await button("Allow Access").click();
    await until(() => inFront().includes("com.android.settings"), "the page of the settings");
  },
  "shows the files once access is given": async () => {
    shell(`appops set --uid ${APP} MANAGE_EXTERNAL_STORAGE allow`);
    shell(`am start -W -n ${APP}/.MainActivity`);
    await page.getByRole("link", { name: /^This Phone/ }).click();
    await open("Documents");
    await open("Fileso Test");
    await row("note.txt").waitFor();
  },
  "makes a folder": async () => {
    await button("New Folder").click();
    await page.getByRole("textbox").fill("Made Here");
    await page.keyboard.press("Enter");
    await page.getByText("This folder is empty.").waitFor();
    assert.ok(exists(`${FOLDER}/Made Here`));
  },
  "goes back with the button of the phone, after closing what is open": async () => {
    await button("More Options").click();
    await page.getByRole("dialog").waitFor();
    pressBack();
    await page.getByRole("dialog").waitFor({ state: "detached" });
    await page.getByText("This folder is empty.").waitFor();
    pressBack();
    await row("note.txt").waitFor();
  },
  "copies a file and a folder": async () => {
    await select("note.txt");
    await select("Folder");
    await button("Copy").click();
    await open("Target");
    await button("Copy Here").click();
    await row("note.txt").waitFor();
    await row("Folder").waitFor();
    assert.equal(read(`${FOLDER}/Target/note.txt`), "hello");
    assert.equal(read(`${FOLDER}/Target/Folder/Inner/deep.txt`), "deep");
    assert.ok(exists(`${FOLDER}/note.txt`));
  },
  "keeps both when a name is taken": async () => {
    await select("note.txt");
    await button("Copy").click();
    await button("Copy Here").click();
    await row("note (2).txt").waitFor();
  },
  "renames, but not over another file": async () => {
    await select("note (2).txt");
    await more("Rename");
    await page.getByRole("textbox").fill("note.txt");
    await page.keyboard.press("Enter");
    await page.getByRole("alert").waitFor();
    await page.getByRole("textbox").fill("list.txt");
    await page.keyboard.press("Enter");
    await row("list.txt").waitFor();
    assert.equal(read(`${FOLDER}/Target/list.txt`), "hello");
  },
  moves: async () => {
    await button("Clear Selection").or(button("Back")).first().waitFor();
    if (await button("Clear Selection").isVisible()) await button("Clear Selection").click();
    await select("list.txt");
    await more("Move");
    await page.getByRole("link", { name: "Fileso Test", exact: true }).click();
    await button("Move Here").click();
    await row("list.txt").waitFor();
    assert.ok(!exists(`${FOLDER}/Target/list.txt`));
  },
  deletes: async () => {
    await select("list.txt");
    await button("Delete").click();
    await page.getByRole("dialog").getByRole("button", { name: "Delete" }).click();
    await until(() => !exists(`${FOLDER}/list.txt`), "the file is gone");
  },
  "shows a picture": async () => {
    await open("pixel.png");
    await page.waitForFunction(
      () => document.querySelector('[alt="pixel.png"]')?.naturalWidth === 1
    );
  },
  "opens a file with another app": async () => {
    await button("Open With").click();
    await until(() => !inFront().includes("MainActivity"), "the list of apps");
    await returnToApp();
    pressBack();
    await row("note.txt").waitFor();
  },
  "copies to a memory card and moves from it": async () => {
    await select("note.txt");
    await button("Copy").click();
    await tab("Home").click();
    const card = page.getByRole("link", { name: /used$/ }).nth(1);
    await card.waitFor();
    const share = decodeURIComponent((await card.getAttribute("href")).split("/")[2]);
    const folder = `/storage/${share.toUpperCase()}`;
    shell(`rm -f '${folder}/note.txt'`);
    await card.click();
    await button("Copy Here").click();
    await row("note.txt").waitFor();
    await until(() => exists(`${folder}/note.txt`), "the copy on the card");
    await select("note.txt");
    await more("Move");
    await button("Back").click();
    await page.getByRole("link", { name: /^This Phone/ }).click();
    await open("Documents");
    await open("Fileso Test");
    await open("Made Here");
    await button("Move Here").click();
    await row("note.txt").waitFor();
    assert.equal(read(`${FOLDER}/Made Here/note.txt`), "hello");
    assert.ok(!exists(`${folder}/note.txt`));
  },
  "adds a connection": async () => {
    await tab("Network").click();
    await button("Add Connection").click();
    await button("WebDAV").click();
    await page.getByLabel("Name", { exact: true }).fill("Test Server");
    // The emulator's address for the machine it runs on.
    await page.getByLabel("Address").fill(`http://10.0.2.2:${server.address().port}`);
    await page.getByText("Without encryption").waitFor();
    await page.getByLabel("Username").fill("tester");
    await page.getByLabel("Password", { exact: true }).fill("wrong");
    await button("Connect").click();
    await page.getByRole("alert").waitFor();
    await page.getByLabel("Password", { exact: true }).fill(PASSWORD);
    await button("Connect").click();
    await page.getByRole("link", { name: /Test Server/ }).click();
    await row("slow.bin").waitFor();
  },
  "downloads while another app is in front": async () => {
    await button("Actions for slow.bin").click();
    await button("Download To Phone").click();
    await until(staysActive, "the service that keeps the app alive");
    shell("input keyevent KEYCODE_HOME");
    await until(() => !inFront().includes(APP), "the start screen of the phone");
    assert.ok(!exists(DOWNLOADED), "It was too fast to tell.");
    await until(() => exists(DOWNLOADED), "the whole file");
    assert.equal(shell(`stat -c %s ${DOWNLOADED}`), String(SLOW_BYTES));
    assert.ok(!inFront().includes(APP));
    await until(() => !staysActive(), "the service is gone");
  },
  "remembers a connection and its password": async () => {
    await device.close();
    shell(`am force-stop ${APP}`);
    await connect();
    await tab("Network").click();
    await page.getByRole("link", { name: /Test Server/ }).click();
    await row("slow.bin").waitFor();
    await tab("Home").click();
    await page.getByRole("link", { name: /^This Phone/ }).click();
    await open("Documents");
    await open("Fileso Test");
    await open("Made Here");
  },
  "works without a network": async () => {
    shell("cmd connectivity airplane-mode enable");
    await page.reload();
    await page.getByRole("link", { name: "Fileso Test", exact: true }).click();
    await open("Folder");
    await open("Inner");
    await row("deep.txt").waitFor();
    shell("cmd connectivity airplane-mode disable");
  },
};

let current = "";
await connect();
try {
  for (const [name, step] of Object.entries(steps)) {
    current = name;
    await step();
    await page.screenshot({ path: path.join(SCREENSHOTS, `${name}.png`) }).catch(() => {});
    process.stdout.write(`ok   ${name}\n`);
  }
  shell(`rm -rf '${FOLDER}' ${DOWNLOADED}`);
} catch (error) {
  process.stdout.write(`FAIL ${current}\n`);
  const connected = await page
    .evaluate(() => window.__TAURI_INTERNALS__.invoke("connect"))
    .catch(String);
  process.stdout.write(`${inFront()}\nconnected: ${connected !== null}\n`);
  await device.screenshot({ path: path.join(SCREENSHOTS, "failure.png") });
  process.stdout.write(
    `${await page.locator("body").innerText({ timeout: 2000 }).catch(String)}\n`
  );
  throw error;
} finally {
  await device.close();
  server.closeAllConnections();
  server.close();
}
