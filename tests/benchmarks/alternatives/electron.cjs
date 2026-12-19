const { app, BrowserWindow } = require("electron");
const { join } = require("node:path");
let win;
app.whenReady().then(() => {
  win = new BrowserWindow({
    width: 1000,
    height: 760,
    x: 55,
    y: 55,
    webPreferences: {
      nodeIntegration: false,
      contextIsolation: true,
      sandbox: true,
    },
  });
  win.loadFile(join(__dirname, "fixture.html"), { hash: process.argv.at(-1) });
});
app.on("window-all-closed", () => app.quit());
