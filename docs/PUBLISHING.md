# GitHub publishing guide

This guide prepares the repository for a first push. Replace `<OWNER>` with the GitHub username or organization that will own the repository.

## Recommended repository identity

- **Repository name:** `rustcore-engineering-fieldbook`
- **Display name:** Rustcore Engineering Fieldbook
- **Description:** `A model-neutral Rust engineering playbook and AI-agent skill suite for Rust-native architecture, secure coding, memory/CPU reliability, performance, testing, and project setup.`
- **Visibility:** Public, if you intend community discovery and open-source reuse.
- **License:** MIT (already included in `LICENSE`; review attribution and publishing rights before release).
- **Default branch:** `main`.

Suggested GitHub topics:

`rust` `rust-lang` `rust-engineering` `rust-architecture` `agent-skills` `ai-agents` `coding-agents` `llm` `software-architecture` `memory-safety` `application-security` `performance` `async-rust` `cargo` `developer-tools`

The repository slug is designed to combine a distinctive project identity (`rustcore`) with searchable subject terms (`engineering`, `fieldbook`). A name search cannot reserve it globally: repository-name availability depends on the owner namespace. Confirm `https://github.com/<OWNER>/rustcore-engineering-fieldbook` before publishing.

## Step 1 — Review before publishing

From the repository root:

```sh
python3 scripts/validate_skills.py
git status --short
```

Review the following manually:

- Confirm the MIT license is appropriate and that you have rights to publish the included material.
- Review `references/research-sources.md` and keep source attributions intact.
- Remove any personal, customer, proprietary, or confidential material before the repository becomes public.
- Review all examples for project-specific assumptions; examples are references, not universal templates.
- Confirm the README describes the actual contents and limitations.

Do not publish if validation fails or if confidential material is present.

## Step 2 — Create an empty GitHub repository

1. Sign in to GitHub and open <https://github.com/new>.
2. Select the owner account or organization.
3. Enter `rustcore-engineering-fieldbook` as the repository name.
4. Paste the description above.
5. Select **Public** if open-source discovery is intended; otherwise choose **Private**.
6. Do **not** initialize it with a README, `.gitignore`, or license. Those files already exist locally.
7. Create the repository.

## Step 3 — Extract and open the prepared project

Extract the supplied `rustcore-engineering-fieldbook.zip`. Open a terminal in the extracted `rustcore-engineering-fieldbook/` directory—the directory containing `README.md`, `SKILL.md`, `LICENSE`, and `scripts/`.

Do not run Git commands from the parent directory.

## Step 4 — Initialize Git and inspect the first commit

```sh
git init -b main
git add .
git diff --cached --check
git status --short
```

Inspect the staged file list. Confirm it contains the intended documentation, skills, examples, validator, and `.github/` files. It should not contain `.env` files, API tokens, private keys, local build directories, or unrelated files.

Set a commit identity if Git requests one:

```sh
git config user.name "YOUR NAME"
git config user.email "YOUR VERIFIED EMAIL"
```

Then create the initial commit:

```sh
git commit -m "Initial release: Rustcore Engineering Fieldbook"
```

## Step 5 — Connect and push

```sh
git remote add origin https://github.com/<OWNER>/rustcore-engineering-fieldbook.git
git push -u origin main
```

If you use SSH instead of HTTPS:

```sh
git remote add origin git@github.com:<OWNER>/rustcore-engineering-fieldbook.git
git push -u origin main
```

Use one remote command, not both. Replace `<OWNER>` with the actual owner. Authenticate through GitHub's supported credential manager, browser flow, or SSH key. Do not put a personal access token in the remote URL or shell history.

## Step 6 — Configure the GitHub repository page

On the repository page:

1. Set **About → Description** to the description above.
2. Add the suggested topics. Use the most relevant topics first.
3. Confirm `README.md` is rendered as the repository landing page.
4. Keep Issues enabled for bug reports and improvements.
5. Enable Discussions if you want open-ended design and usage questions; otherwise leave it disabled.
6. In **Settings → Security**, enable private vulnerability reporting if available for the repository.
7. Confirm the default branch is `main`.

GitHub Actions should run the `Validate repository` workflow on pushes and pull requests. Check the **Actions** tab and confirm it succeeds. The workflow validates skill metadata and internal links; it does not compile the Rust examples or prove security.

## Step 7 — Verify the pushed repository

```sh
git remote -v
git status --short
git log -1 --oneline
```

Open the GitHub repository URL and verify:

- The README is displayed correctly.
- The `skills/` and `references/` folders are present.
- The license is detected as MIT.
- The latest commit appears on `main`.
- The validation workflow is green.

## Step 8 — Create the first version tag (optional)

After reviewing the public repository and successful workflow run:

```sh
git tag -a v0.1.0 -m "Rustcore Engineering Fieldbook v0.1.0"
git push origin v0.1.0
```

Create a GitHub Release from tag `v0.1.0` and summarize the initial skill suite, architecture references, security/reliability guidance, and known limitations. Do not label the release production-certified or claim universal host compatibility.

## Updating later

```sh
git pull --ff-only
python3 scripts/validate_skills.py
git status --short
```

Create a branch for changes, update affected documentation and `CHANGELOG.md`, run validation, commit, push the branch, and open a pull request. Avoid force-pushing shared branches unless there is a deliberate repository-maintenance reason.
