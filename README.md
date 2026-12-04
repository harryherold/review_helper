# review_helper



https://github.com/user-attachments/assets/981f277a-9276-4fa8-928b-69bb7a5b0652



review_helper is a standalone code review tool that runs locally on the system and provides an graphical user interface.
The tool provides following functionality:

* Adding Git repositories and creating reviews
* Determine changes based on two commits or against a working copy
* Inspect a selected file in an integrated diff view, with changes highlighted in the scrollbar
* File changes can also be visualized using an external tool such as meld, vscode, or another configured editor
* Mark changed files and add notes to them, including notes on individual lines in the file diff; drag and drop a line note to move it to another line, or copy it to another line
* Detect notes whose file or line context disappears after re-diffing; review and repair their context in the notes view
* Hide the review bar when it is not needed
* Apply various filter, sort mechanisms in different views
* Store review result based on text files (markdown, toml)

## Supported Platforms

* Linux
* Windows
* Macos

## Requirements to run

review_helper requires git to be installed!

## Getting review_helper

* download the release for you target system from GitHub
* build from source

## Build from source

First checkout the source from GitHub and execute the following commands:

```
~> cargo build --release
```

The binary can be found in the target folder.
In order to improve the font rendering set following enviroment variable `SLINT_BACKEND=winit-skia`.
