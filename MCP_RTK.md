# Codex local tooling: Topcoat reference + Codebase Memory MCP + RTK

These tools are **developer machine tools**, not dependencies of the production web container. Do not install them inside Docker images. This document proposes a setup; the environment running Codex must execute and verify it locally.

## 1. Topcoat source checkout and offline reference

```bash
mkdir -p "./.vendor-reference"
git clone --filter=blob:none https://github.com/tokio-rs/topcoat.git \
  "./.vendor-reference/topcoat"
cd "./.vendor-reference/topcoat"
git rev-parse HEAD
sed -n '1,200p' llms.txt
```

**Pin and record the commit hash** in `docs/TOPCOAT_REVISION.md`. Do not copy entire framework into application. Never commit large source reference checkout; `.gitignore` must exclude `.vendor-reference/`. Reference repo should be read-only for agent work except explicit updates. Use the `examples/` and `docs/` of the same checked-out commit. Evaluate published release vs git checkout for repeatable builds; no auto upgrade.

## 2. Codebase Memory MCP

Canonical project: https://github.com/DeusData/codebase-memory-mcp . Its README documents a native local indexer with Codex support. Review the upstream installer before executing. Example:

```bash
# Inspect BEFORE executing third-party installer
curl -fsSLo /tmp/codebase-memory-install.sh \
  https://raw.githubusercontent.com/DeusData/codebase-memory-mcp/main/install.sh
less /tmp/codebase-memory-install.sh
# After reviewing source/checksum/release trust:
bash /tmp/codebase-memory-install.sh
codebase-memory-mcp install
```

Use supported Codex MCP integration (inspect installed version and `codex mcp list`) and index **both** application repo and Topcoat reference, separate indexed projects if the MCP supports multi-workspace. Ask Codex to run a structural lookup before bulk reading of reference files. If current CLI syntax differs, derive from the installed `--help`; don't hallucinate commands. Keep codebase index data private/local and ignore it from Git.

## 3. RTK

Canonical: https://github.com/rtk-ai/rtk . **RTK is a CLI command-output filter**, not codebase-memory MCP. Review binaries/releases and execute under the configured developer toolchain only. Consult repository's current Codex integration docs rather than assuming old hooks work. RTK may reduce verbose cargo/rg/git output but must not suppress critical diagnostics for debugging; rerun plain command when investigating an error. Verify `rtk --version` and `rtk --help`, then integrate Codex where officially supported. Avoid piping install scripts blindly.

## 4. Agent source usage rules

1. Inspect upstream `llms.txt` before writing any Topcoat-specific component; retrieve matching docs/examples for `shard`, `procedure`, signals, `live!`, router and asset integration.
2. Prefer Codebase Memory graph query for symbol location/callers/dependencies; read precise source ranges afterward; avoid tool noise.
3. Use RTK for verbose noncritical tool output (tests/listing) only; preserve full logs on failures and audit CI.
4. Do not index `.env`, provider secrets, cached personal data or production snapshots.
5. Document measurements if claiming optimization; 60–90% savings in a README is marketing, not a measured result for this project.
