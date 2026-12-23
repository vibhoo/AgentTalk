# AgentTalk

A Google Talk-inspired messenger for macOS. Double-click a teammate, choose a project, and chat in a small window that snaps to your contact list.

| <img src="ui/alex.png" width="76" alt="Alex"> | <img src="ui/maya.png" width="76" alt="Maya"> | <img src="ui/sam.png" width="76" alt="Sam"> |
| :---: | :---: | :---: |
| **Alex · Developer** | **Maya · Designer** | **Sam · Code reviewer** |
| Trace bugs and implement fixes | Review flows and accessibility | Find regressions and missing tests |

All three teammates use your local Codex CLI sign-in. Each has a separate conversation and project folder. This is an experimental desktop app built with Tauri, Rust, and plain JavaScript.

## Download for macOS

[Download AgentTalk v0.1.0 for Apple Silicon](https://github.com/vibhoo/AgentTalk/releases/download/v0.1.0/AgentTalk-0.1.0-macOS-arm64.zip) (M-series Macs). Unzip the download, drag **AgentTalk.app** into Applications, then [connect your teammates](#connect-your-teammates).

This experimental build is ad hoc signed and has no Apple notarization. macOS may block the first launch. See the [release notes](https://github.com/vibhoo/AgentTalk/releases/tag/v0.1.0) for the checksum and first-launch guidance.

## Build and run on macOS

Install these tools first.

- Xcode Command Line Tools. Run `xcode-select --install` if they’re missing.
- [Node.js](https://nodejs.org/) with npm. The project was tested with Node 24.
- [Rust and Cargo](https://rustup.rs/) using the stable toolchain. After installing with rustup, open a new terminal or run `source "$HOME/.cargo/env"`.

Clone this repository using GitHub’s **Code** menu, or download and extract the ZIP. In Terminal, open the project directory containing `package.json`. The first build needs internet access to download dependencies.

### Run during development

```sh
npm ci
npm run dev
```

The first Rust build can take several minutes. Press Control-C in Terminal to stop the development process.

### Build a standalone app

Run `npm ci` first if you skipped the development step.

```sh
npm run build
open src-tauri/target/release/bundle/macos/AgentTalk.app
```

You can also drag `AgentTalk.app` from that folder into Applications. The build uses a local ad hoc signature and is intended for use on the Mac that built it.

## Connect your teammates

Install the [Codex CLI](https://developers.openai.com/codex/cli/) to use Alex, Maya, and Sam. You can build and open the app without signing in.

AgentTalk launches `~/.local/bin/codex`. If your installation is elsewhere, run the following in a terminal where `codex` works. This creates a link only if the destination is missing.

```sh
if [ ! -e "$HOME/.local/bin/codex" ] && command -v codex >/dev/null; then
  mkdir -p "$HOME/.local/bin"
  ln -s "$(command -v codex)" "$HOME/.local/bin/codex"
fi
"$HOME/.local/bin/codex" login status
```

If you’re signed out, select **Connect** in AgentTalk and finish signing in through the browser, or run `"$HOME/.local/bin/codex" login`. Reopen AgentTalk after changing the CLI installation or signing in from Terminal.

### Try a first task

1. Double-click **Alex** and choose a trusted project folder.
2. Start in **Chat** and ask “Where does this project handle keyboard input?” Chat requests read-only access.
3. Switch to **Task** when you want edits. For example, ask “Add a test for the Enter key and run it.”
4. Optionally check **Ask Sam to review** before assigning the task. After Alex replies, Sam inspects the working folder in a fresh read-only session. Alex then summarizes the findings in the original chat. These two additional Codex turns count toward your usage. Sam’s own chat stays separate.

> **Task can run commands and change files without further confirmation.** Save your work first. Avoid simultaneous edits to the same files. Sam can see unrelated changes in the project, and review findings never trigger automatic fixes.

### Optional providers

Claude and Gemini support text chat only. Click **Connect** and supply a provider API key. API charges may apply separately from consumer subscriptions. AgentTalk keeps keys in memory until you quit and sends the active chat history to the selected provider with each message.

## Everyday controls

- Search by name or role. Use the arrow keys and Return to open a contact.
- Press Return to send or Shift-Return to insert a line break.
- Double-click a chat title bar to collapse or restore it. Drag the window away to detach it. Align its top edge beside the roster to snap it back.
- Close a chat to hide it. Close the contact list to quit. Keep the app running until the final reply. Closing a window does not guarantee cancellation.

Changing projects, starting a new chat, or quitting clears the conversation view. Codex may retain transcripts locally and use configured integrations. Avoid sharing secrets in prompts or project files.

## Run the tests

From the repository root, after `npm ci`, run the JavaScript and Rust tests. These use simulated responses and do not require provider credentials.

```sh
node --test test/*.cjs
cargo test --manifest-path src-tauri/Cargo.toml
```

To test title-bar collapse and restore in a macOS desktop session, run the native window test.

```sh
clang -fobjc-arc -framework Cocoa test/rollup.m src-tauri/src/rollup.m -o src-tauri/target/rollup-test
src-tauri/target/rollup-test
```

## License

[MIT](LICENSE)
