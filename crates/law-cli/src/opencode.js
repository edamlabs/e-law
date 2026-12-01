// e-law — the law checked as the agent works, in OpenCode (server plugin API v2, as opencode 2.2's own): after an edit
// or a write, `law hook edit` on the file, its findings appended to what the tool returns; when a turn succeeds,
// `law hook stop`, whose exit 2 reopens the turn with the findings. Both receive the JSON Claude Code sends, so one
// command serves both harnesses. Written by `law hooks install --harness opencode`; removed by `law hooks uninstall`.

import { spawn } from "node:child_process";

const LAW = "__LAW__";
const EDITS = new Set(["edit", "write"]);
const PREFIX = "opencode.tool.";
const SUCCEEDED = "session.execution.succeeded";

const run = (args, stdin, cwd) =>
  new Promise((resolve) => {
    const child = spawn("/bin/sh", ["-c", `${LAW} ${args}`], { cwd, stdio: ["pipe", "pipe", "pipe"] });
    const errors = [];
    child.stderr.on("data", (chunk) => errors.push(chunk));
    child.on("error", (error) => resolve({ code: -1, stderr: String(error) }));
    child.on("close", (code) => resolve({ code, stderr: Buffer.concat(errors).toString("utf8") }));
    child.stdin.on("error", () => {});
    child.stdin.end(JSON.stringify(stdin));
  });

export default {
  id: "e-law",
  setup(ctx) {
    const reopened = new Set();
    const fail = (where) => (error) => console.error(`e-law: ${where}: ${error}`);
    void ctx.tool
      .hook("execute.after", async (payload) => {
        const tool = (payload.tool ?? "").replace(PREFIX, "");
        const path = payload.input?.path ?? payload.input?.filePath;
        if (payload.status !== "completed" || !EDITS.has(tool) || !path) return;
        const cwd = ctx.location.directory;
        const { code, stderr } = await run("hook edit", { cwd, tool_name: "Edit", tool_input: { file_path: path } }, cwd);
        if (code !== 2) return;
        const output = typeof payload.result?.output === "string" ? payload.result.output : "";
        payload.result = { ...payload.result, output: `${output}\n\n${stderr.trim()}`.trim() };
      })
      .catch(fail("tool.execute.after"));
    const controller = new AbortController();
    void (async () => {
      for await (const event of ctx.event.subscribe({ signal: controller.signal, types: [SUCCEEDED] })) {
        const sessionID = event.data?.sessionID;
        const cwd = event.location?.directory ?? ctx.location.directory;
        const again = reopened.delete(sessionID);
        const { code, stderr } = await run("hook stop", { session_id: sessionID, cwd, stop_hook_active: again }, cwd);
        if (code === 2) {
          reopened.add(sessionID);
          await ctx.session.prompt({ sessionID, text: stderr.trim() }).catch(fail("session.prompt"));
        }
      }
    })().catch(() => {});
    return () => controller.abort();
  },
};
