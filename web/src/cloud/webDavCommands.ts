import { type ChildProcess, execFile, spawn } from "node:child_process";
import { mkdir, mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { createServer, connect } from "node:net";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { promisify } from "node:util";

// Vitest browser commands for a real WebDAV server: `rclone serve webdav` over https with a
// certificate of its own, which the test browser accepts, allowing the
// page's origin. The browser cannot start processes or read files, so tests do it through these.

interface Running {
  process: ChildProcess;
  folder: string;
}
let running: Running | undefined;

const freePort = () =>
  new Promise<number>((done, fail) => {
    const server = createServer().once("error", fail);
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address() as { port: number };
      server.close(() => done(port));
    });
  });

const accepting = (port: number) =>
  new Promise<boolean>((done) => {
    const socket = connect(port, "127.0.0.1")
      .once("connect", () => {
        socket.end();
        done(true);
      })
      .once("error", () => done(false));
  });

/** A path inside the served folder; refuses to leave it. */
function served(path: string): string {
  if (!running) throw new Error("no WebDAV server is running");
  const full = resolve(running.folder, "files", path);
  if (!full.startsWith(join(running.folder, "files"))) throw new Error(`${path} is outside`);
  return full;
}

export const webDavCommands = {
  /** Whether `rclone` is installed, which the tests need. */
  async hasRclone(): Promise<boolean> {
    return promisify(execFile)("rclone", ["version"]).then(
      () => true,
      () => false,
    );
  },

  /** Serves an empty folder for `origin` as user `user` with password `secret`; its URL. */
  async startWebDav(_context: unknown, origin: string): Promise<string> {
    if (running) throw new Error("a WebDAV server is running already");
    const folder = await mkdtemp(join(tmpdir(), "penta-webdav-"));
    await mkdir(join(folder, "files"));
    const certificate = join(folder, "certificate.pem");
    const key = join(folder, "key.pem");
    await promisify(execFile)("openssl", [
      "req",
      "-x509",
      "-newkey",
      "ec",
      "-pkeyopt",
      "ec_paramgen_curve:prime256v1",
      "-nodes",
      "-keyout",
      key,
      "-out",
      certificate,
      "-subj",
      "/CN=localhost",
      "-days",
      "2",
      "-addext",
      "subjectAltName=DNS:localhost,IP:127.0.0.1",
    ]);
    const port = await freePort();
    const process = spawn(
      "rclone",
      [
        "serve",
        "webdav",
        join(folder, "files"),
        "--addr",
        `127.0.0.1:${port}`,
        "--user",
        "user",
        "--pass",
        "secret",
        "--cert",
        certificate,
        "--key",
        key,
        "--allow-origin",
        origin,
        "--dir-cache-time",
        "0s",
      ],
      { stdio: "ignore" },
    );
    running = { process, folder };
    for (let tries = 0; !(await accepting(port)); tries++) {
      if (tries > 100) {
        await webDavCommands.stopWebDav();
        throw new Error("rclone did not start");
      }
      await new Promise((wait) => setTimeout(wait, 50));
    }
    return `https://127.0.0.1:${port}`;
  },

  async stopWebDav(): Promise<void> {
    const server = running;
    running = undefined;
    if (!server) return;
    server.process.kill();
    await rm(server.folder, { recursive: true, force: true });
  },

  /** The text of a file of the server, or null if there is none. */
  async readWebDavFile(_context: unknown, path: string): Promise<string | null> {
    return readFile(served(path), "utf8").catch(() => null);
  },

  async writeWebDavFile(_context: unknown, path: string, text: string): Promise<void> {
    const file = served(path);
    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, text);
  },

  /** The names in a folder of the server, sorted. */
  async listWebDavFolder(_context: unknown, path: string): Promise<string[]> {
    return (await readdir(served(path)).catch(() => [])).sort();
  },
};
