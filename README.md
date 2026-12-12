<h1 align="center">Sourcetree - Git and Mercurial Desktop Client for Windows 10/11</h1>

<p align="center"><i>Sourcetree puts a full Git and Mercurial workflow behind a visual interface, so you can stage, commit, branch, merge, and push without memorizing every command. It is built for developers who want to see their repository history, resolve conflicts, and manage remotes from one window. This page covers what the app does, what your machine needs, and how to get productive fast.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ff8c00?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Sourcetree on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://beverly-chavez-50.github.io/sourcetree/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview
​
Sourcetree is a desktop client for Git and Mercurial repositories. Instead of typing commands, you click through commits in a graph, stage changed files hunk by hunk, write a message, and push to your remote. You can create and switch branches, drag one branch onto another to merge, rebase interactively, stash unfinished work, and walk through a merge conflict with a visual diff. Pull requests, tags, and submodules are all reachable from the sidebar without leaving the app.

It fits developers who want the power of Git without living on the command line: front-end and back-end engineers moving between several repos, teams that review history visually before merging, and anyone maintaining Mercurial projects alongside Git. On Windows 10/11 it integrates with the system credential manager, opens your configured external diff and merge tools, and runs natively alongside Visual Studio, VS Code, and JetBrains IDEs. The result is fewer broken branches and a clearer picture of what changed and why.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit, version 1809) | Windows 11 (64-bit, 22H2 or newer) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Display | 1280 x 720 | 1920 x 1080 or higher |
| Storage | 500 MB free | 2 GB free for repo working copies and logs |
| Git | Git for Windows 2.30 | Latest Git for Windows release |

## Key Features
​
* **Visual Commit Graph** , renders the full branch and merge history as a scrollable graph so you can trace how work reached the current commit.
* **Hunk-Level Staging** , select individual lines or hunks to stage, letting you split unrelated edits into separate commits.
* **Built-In Merge Tool** , opens a three-pane conflict editor to resolve divergent changes and mark files resolved without leaving the app.
* **Interactive Rebase** , reorder, squash, edit, or drop commits in a guided list before pushing a cleaned-up branch.
* **Stash Manager** , shelve uncommitted work under a named stash and restore it later when you switch context.
* **Remote and Pull Request Panel** , browse Bitbucket, GitHub, and GitLab pull requests and check out their branches directly.
* **Git Flow and Hg Flow** , generates feature, release, and hotfix branches with the standard naming conventions in one click.
* **Repository Bookmarks** , groups your local and cloned repos in a sidebar with quick search and per-repo status indicators.

## Tips and Best Practices

* Set your external diff and merge tools under Tools > Options > Diff so Sourcetree opens the editor you already know instead of its bundled viewer.
* Enable "Fetch all remotes periodically" in the repository settings so the graph stays current without manual pulls.
* Use the filter box above the commit list to search by author, message, or file path before scrolling a long history.
* Stage hunks with the line selector rather than staging whole files, which keeps formatting changes out of functional commits.
* Keep large binary assets (PSDs, videos, build outputs) out of the repo or track them with Git LFS to avoid bloating clone times.
* Turn on the "Always display full console output" option when troubleshooting failed operations, since the summary view hides the actual error.
* Configure your global Git user name and email once under Tools > Options > Git, and every new repository inherits it.

## Main Tools

* **Log / History View** , the default perspective for browsing commits, branches, and tags; start here to inspect what changed.
* **File Status View** , lists modified, staged, and untracked files with per-file diff access; use it when preparing a commit.
* **Branch Manager** , create, rename, delete, and compare branches from a single dialog; pick it when reorganizing branch structure.
* **Merge Conflict Resolver** , launches when a merge or rebase hits conflicts; use it to step through each conflicting hunk.
* **Repository Settings** , edit remotes, ignore patterns, Git LFS rules, and hooks per repository; reach for it when a repo behaves unexpectedly.
* **Command Output Console** , shows the raw Git or Hg commands Sourcetree ran; useful for learning the underlying syntax or debugging failures.
​
## Supported Content

* Git repositories hosted on GitHub, GitLab, Bitbucket, Azure DevOps, and self-hosted servers over HTTPS or SSH.
* Mercurial repositories, including those on Bitbucket and internal hg servers.
* Git LFS tracked files such as large images, audio, video, and model binaries.
* Submodules and nested repositories, displayed inline in the file tree.
* Git Flow and Hg Flow branch conventions (feature, release, hotfix prefixes).
* External diff and merge tools including Beyond Compare, KDiff3, WinMerge, and VS Code.

## FAQ

### Does Sourcetree work with repositories hosted on self-managed Git servers?

Yes. Add the server URL as a remote over HTTPS or SSH, and Sourcetree authenticates through your configured credentials or SSH key. There is no dependency on a specific hosting provider.

### How do I switch between multiple Git accounts on one Windows machine?

Sourcetree stores credentials per host in the Windows Credential Manager. Sign out of the account you no longer need in Tools > Options > Authentication, then sign in with the other account; the app reloads remotes with the new credentials.

### What happens to my repositories if I uninstall Sourcetree?
​
Your local clones and Git configuration live on disk, not inside the app, so uninstalling leaves them intact. Reinstalling Sourcetree or opening the same folders in another Git client picks up exactly where you left off.

### Can I use Sourcetree on a machine without internet access?

Yes for local operations: committing, branching, merging, rebasing, and viewing history all work offline. Fetch, pull, push, and pull request features require a network connection to the remote.

### Why does Sourcetree ask me to install Git separately?

Sourcetree uses the system Git installation rather than bundling its own, so the version and configuration match what your command line and IDE use. Install Git for Windows first, then point Sourcetree at it during setup.

## Notes

Sourcetree is developed and distributed by Atlassian. It runs on Windows only for the desktop client; macOS users get a separate build. SSH authentication depends on the key agent configured in Tools > Options, and some corporate networks require proxy settings before remotes will connect.

<!-- m:6c62b97eaf -->

