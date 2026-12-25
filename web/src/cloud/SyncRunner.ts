import type { SyncRequest, SyncRun, WebDavProtocol } from "../../generated/penta_web.js";
import type { SyncFolder } from "./FileFolder";
import type { SyncState } from "./SyncState";
import { type Fetch, runExchange } from "./WebDavSender";

/** What Cloud Backing is doing, for the user. */
export type SyncStatus = "upToDate" | "syncing" | "offline" | "accessLost" | "full";

/** What a step needs to answer its requests. */
export interface StepContext {
  /** The step to run, made for the folder's merge rule. */
  run: SyncRun;
  protocol: WebDavProtocol;
  send: Fetch;
  /** The folder's files: Drawings, Book Files, the Books' state or Notes. */
  files: SyncFolder;
  state: SyncState;
  /** Set once a put has found the folder for uploads there; shared by the steps of one cloud folder. */
  incoming: { known: boolean };
  /** Ask before every request: a step whose connection was dropped stops. */
  cancelled: () => boolean;
  /** Called after every answer, for the round to tell how far it is. */
  onAnswered?: () => void;
}

/**
 * Runs one Sync step: answers the step machine's requests with the Drawing
 * store, the Sync state and the WebDAV protocol over `fetch`, until it is
 * done. The stamp of a local Drawing is its modification time and size.
 * False if the step was cancelled. The caller frees `run`.
 */
export async function runSyncStep(context: StepContext): Promise<boolean> {
  const { run } = context;
  let request = run.start();
  while (request) {
    if (context.cancelled()) return false;
    const current = request;
    try {
      request = await answer(run, current, context).catch((error) =>
        run.fail("failed", String(error)),
      );
    } finally {
      current.free();
    }
    context.onAnswered?.();
  }
  return true;
}

/** Answers `request`; returns the step's next one. */
async function answer(
  run: SyncRun,
  request: SyncRequest,
  { protocol, send, files, state, incoming }: StepContext,
): Promise<SyncRequest | undefined> {
  const { kind, file } = request;
  switch (kind) {
    case "listCloud": {
      const result = await runExchange(protocol.list(), send);
      if (result.error) return run.fail(result.error, result.message);
      return run.answerCloud(
        result.blobs.map((b) => b.name),
        result.blobs.map((b) => b.marker),
      );
    }
    case "listLocal": {
      const listed = await files.files();
      return run.answerLocal(
        listed.map((f) => f.file),
        listed.map((f) => `${f.modified} ${f.size}`),
        Float64Array.from(listed, (f) => f.modified),
      );
    }
    case "readLocal":
      return run.answerBytes(await files.read(file));
    case "readMarks": {
      const { marker, stamp } = await state.marks(file);
      return run.answerMarks(marker, stamp);
    }
    case "readSynced": {
      const synced = await state.synced(file);
      return run.answerSynced(synced?.bytes, synced?.marker);
    }
    case "listSynced":
      return run.answerNames(await state.names());
    case "writeSynced":
      await state.remember(file, request.takeBytes(), request.marker);
      return run.answerDone();
    case "writeStamp":
      await state.rememberStamp(file, request.stamp);
      return run.answerDone();
    case "forgetSynced":
      await state.forget(file);
      return run.answerDone();
    case "download": {
      const result = await runExchange(protocol.get(file), send);
      if (result.error) return run.fail(result.error, result.message);
      return run.answerBytes(result.data);
    }
    case "upload": {
      const result = await runExchange(
        protocol.put(file, crypto.randomUUID(), request.takeBytes(), incoming.known),
        send,
      );
      incoming.known = !result.error;
      if (result.error) return run.fail(result.error, result.message);
      return run.answerDone();
    }
    case "deleteCloud": {
      const result = await runExchange(protocol.delete(file), send);
      if (result.error) return run.fail(result.error, result.message);
      return run.answerDone();
    }
    case "writeLocal":
      return run.answerHappened(
        await files.writeIfHolding(file, request.takeBytes(), request.takeExpected()),
      );
    case "renameLocal":
      return run.answerHappened(
        await files.renameIfHolding(file, request.to, request.takeExpected()!),
      );
    case "deleteLocal":
      return run.answerHappened(await files.deleteIfHolding(file, request.takeExpected()!));
    default:
      return run.fail("failed", `unknown request ${kind}`);
  }
}
