# Using Chalk

[← Back to the quick start](../README.md)

## Installation

### Download the alpha

On Linux x64, open the [alpha release](https://github.com/Zekiah-A/chalk/releases/tag/v0.1.0-alpha.2) and download the file ending in `x86_64-unknown-linux-musl.tar.gz`. Extract it using your file manager and open a terminal in the extracted folder. Run `./chalk` there. This portable build does not need Rust installed.

Commands below use `chalk`. If you are running directly from the extracted folder, use `./chalk` instead. To make it available as `chalk` everywhere, copy it into a directory on your terminal’s PATH; a common Linux choice is:

```sh
mkdir -p ~/.local/bin
install -m 755 chalk ~/.local/bin/chalk
```

If your terminal still cannot find `chalk`, use `./chalk` or add `~/.local/bin` to your PATH.

### Install from source

For Linux or macOS, install [Rust](https://www.rust-lang.org/tools/install), then run:

```sh
cargo install --git https://github.com/Zekiah-A/chalk.git --tag v0.1.0-alpha.2 --locked
```

From a local Chalk checkout, install to `~/.local/bin` with
`cargo install --path . --root "$HOME/.local" --locked`.

Brave or Chromium is needed for sign-in. Opening files automatically also needs a desktop and a suitable viewer. The first compiled alpha is Linux x64; other systems currently use the source installation.

## Sign in

Find your university’s Blackboard address in your browser, then use its domain:

```sh
chalk login learn.youruni.ac.uk
```

Replace the example with your own address. Full HTTPS addresses also work. Sign in normally in the browser window, including MFA. The window closes when Chalk is ready, and your sign-in is saved on this device.

Next time, run `chalk`. If your session expires, run `chalk login` to sign in again. To change university addresses, include the new address in that command.

## Find what you need

Run `chalk`, choose a course, and navigate its sections and folders.

| Key | Action |
| --- | --- |
| Type | Filter the menu |
| ↑ / ↓ | Move between items |
| Enter | Open the selected item |
| Esc | Go back |

Announcements and text are readable in the terminal. Use **Next page**, **Previous page**, and **Back** to move through longer documents. Select a lecture file to download it and open it in your usual PDF, slides, or document viewer. If an item has several files, choose the one you need.

Already downloaded files are reused. Choose **Refresh** if something has changed. The welcome logo disappears after your first menu selection.

To download without opening files:

```sh
chalk browse --save-only
```

## Get a Blackboard URL

```sh
chalk url
chalk url --course CMP-6057A
chalk url --course CMP-6057A --path "Learning Materials" --week 2
```

`chalk url` prints the Courses page. Add `--course` for a course outline,
repeat `--path` for each exact item title, or use `--week` to find a week
within a course or section. A week can be a number or a date in
`YYYY-MM-DD` format if the Blackboard title includes that date.
Blackboard shows a matched folder as a course content result you can
expand. The command prints one HTTPS URL to stdout. Course and content
lookups use your saved sign-in and report missing or ambiguous matches
on stderr.

## Bulk download with chalk grab

To collect Blackboard context for an assignment or an AI agent, use `chalk grab`. Choose a course, select content, announcements, or both, then filter by title, folder path, or file extension. Leave the filter blank to see everything.

The checkbox menu starts with every matching item selected:

- **Space:** select or deselect an item.
- **a:** select or deselect everything.
- **Enter:** export your selection.

Selecting a folder or document includes its contents. To export a single section or item instead, choose its **Export** action while browsing.

The export folder contains your files and their readable text. Start with `CONTEXT.md` for a combined view, or `INDEX.md` to find individual resources. For an AI agent, share the folder so it can consult the original files too. Installing Poppler’s `pdftotext` tool adds extracted PDF text to exports.

## Where things are saved

Individual downloads normally live in `~/.local/state/chalk/downloads`. Export folders are saved under `exports/` in the directory where you started Chalk; the completed export prints its location.

To choose a different download folder:

```sh
chalk browse --out ~/Downloads/chalk
```

Keep your exports private: they can include course materials, announcements, and identifying source links. Your saved sign-in is stored separately on your device.

## If something goes wrong

| Problem | Try this |
| --- | --- |
| `chalk` isn’t found after installation | Reopen your terminal. Check that Rust’s installation completed. |
| Sign-in expired or access denied | Run `chalk login` and complete sign-in again. |
| Browser not found | Install Brave or Chromium. Custom browser paths are covered in the [technical reference](development.md#configuration). |
| A file won’t open | Check the saved path and open it yourself, or install a suitable viewer. A graphical desktop is needed for automatic opening. |
| A file seems out of date | Choose **Refresh**, or start with `chalk browse --fresh`. |
| Your university’s setup doesn’t work | [Report the problem](https://github.com/Zekiah-A/chalk/issues) with the command and error message. Remove personal details, university addresses, cookies, and course materials before posting. |

For submission instructions and deadlines, check the assignment’s submission page too. Some instructions live in tools that Chalk cannot read.

## Check your version

Run `chalk --version` when checking for updates or reporting an issue. Download a newer release to update; your locally saved sign-in and downloads are kept separately from the executable.

## ChatGPT desktop Work mode

From this checkout, install the binary, sign in to Blackboard, then register the local plugin with the Codex CLI:

```sh
cargo install --path . --root "$HOME/.local" --locked
"$HOME/.local/bin/chalk" login
codex plugin marketplace add "$PWD"
codex plugin add chalk@chalk-local
```

For first-time sign-in, include your university domain after `login`. On Linux with systemd, start the service at sign-in:

```sh
install -Dm644 packaging/chalk-mcp.service "$HOME/.config/systemd/user/chalk-mcp.service"
systemctl --user daemon-reload
systemctl --user enable --now chalk-mcp.service
```

Alternatively run `chalk mcp --http` in a terminal on the same machine. The packaged plugin expects port 8765. Other local MCP clients can select a different port with `--port`.

Open a fresh desktop Work chat and select **@Chalk**. Try “find the week 3 slides for [module]”. If Chalk is missing from the picker, restart the desktop app and check Plugins for Chalk under the **Chalk local plugins** marketplace. If the tools report a connection error, check `systemctl --user status chalk-mcp`. For an expired session, run `chalk login` in your terminal and repeat your question.

The service reads your saved session on each call. Attachment links open with your own Blackboard sign-in. The endpoint is for a trusted single-user machine. A cloud chat needs a separate connection, such as a workspace-configured [Secure MCP Tunnel](https://developers.openai.com/api/docs/guides/secure-mcp-tunnels).
