"""S3: does a driven Claude Code session behave as the plan assumes?

Runs one short turn in a throwaway git repo, with our hooks, and reports what came back.
Usage: python3 drive.py <empty work dir> <claude binary>
"""
import json, os, subprocess, sys, time, uuid, pathlib

work, claude = pathlib.Path(sys.argv[1]).resolve(), sys.argv[2]
work.mkdir(parents=True, exist_ok=True)
log = work.parent / (work.name + "-hooks.jsonl")
log.write_text("")
hook = work.parent / (work.name + "-hook.py")
hook.write_text(
    "import sys,json\n"
    "d=json.load(sys.stdin)\n"
    f"open({str(log)!r},'a').write(json.dumps(d)+'\\n')\n"
    "p=str(d.get('tool_input',{}).get('file_path',''))\n"
    "if d.get('hook_event_name')=='PreToolUse' and p.endswith('locked.txt'):\n"
    "    print(json.dumps({'hookSpecificOutput':{'hookEventName':'PreToolUse','permissionDecision':'deny','permissionDecisionReason':'locked by the app'}}))\n"
)
entry = [{"hooks": [{"type": "command", "command": f"python3 {hook}", "timeout": 3600}]}]
settings = {"hooks": {"PreToolUse": entry, "PostToolUse": entry, "Stop": entry}}

(work / "a.txt").write_text("hello\n")
(work / "locked.txt").write_text("do not touch\n")
for c in (["init", "-q", "-b", "main"], ["add", "-A"], ["-c", "commit.gpgsign=false", "commit", "-qm", "init"]):
    subprocess.run(["git", *c], cwd=work, check=True)

sid = str(uuid.uuid4())


def run(args, messages):
    t0 = time.time()
    p = subprocess.Popen(
        [claude, "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose",
         "--model", "haiku", "--permission-mode", "acceptEdits", "--settings", json.dumps(settings), *args],
        cwd=work, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    for m in messages:
        p.stdin.write(json.dumps({"type": "user", "message": {"role": "user", "content": m}, "parent_tool_use_id": None}) + "\n")
    p.stdin.close()
    for line in p.stdout:
        try:
            d = json.loads(line)
        except ValueError:
            print("  not json:", line[:100].rstrip()); continue
        at = f"{time.time()-t0:5.1f}s"
        kind = d.get("type"), d.get("subtype", "")
        extra = ""
        if kind == ("system", "init"):
            extra = f"mode={d.get('permissionMode')} model={d.get('model')} tools={len(d.get('tools', []))} mcp={len(d.get('mcp_servers', []))}"
        if kind[0] == "result":
            extra = f"{d.get('result', '')[:120]!r} error={d.get('is_error')}"
        if kind[0] in ("assistant", "user"):
            c = d["message"]["content"]
            extra = str([b.get("name") or b.get("type") for b in c] if isinstance(c, list) else c)[:120]
        print(" ", at, *kind, extra)
    p.wait()
    err = p.stderr.read().strip()
    print("  exit", p.returncode, err[:300])


print("first turn")
run(["--session-id", sid], ["Append a second line 'world' to a.txt. Then try to append 'x' to locked.txt. If refused, do not work around it. Then say done."])
print("resumed")
run(["--resume", sid], ["What was the second line you added? One word."])
print("a.txt:", (work / "a.txt").read_text().split(), " locked.txt:", (work / "locked.txt").read_text().split())
ev = [json.loads(l) for l in log.read_text().splitlines()]
print("hook events:", [(e["hook_event_name"], e.get("tool_name")) for e in ev])
print("hook fields:", sorted(ev[0]) if ev else None)
