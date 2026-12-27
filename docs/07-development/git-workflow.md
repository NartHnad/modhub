# Git workflow

**Current phase:** Documentation initialization. The existing `docs/initialize-project-documentation` branch was created from `main`. Continue there; there is no `develop` branch.

## Current review path

1. Inspect status, staged/unstaged changes and existing history before editing. Preserve unrelated work.
2. Group documentation by responsibility; stage explicit paths and review the full staged diff and whitespace check before each commit.
3. Use English Conventional Commits: `docs(scope): imperative summary` or `chore(repo): imperative summary`. Skip unchanged files and empty commits.
4. Validate local links/anchors, Markdown, diagrams, traceability and hardware claim boundaries. Keep private diagnostics and credentials outside commits.
5. Fetch and verify `origin` and the current branch. Push normally to `origin/docs/initialize-project-documentation`; never force push. If remote history diverges, preserve work and report it for review.
6. Prepare a manual PR with base `main` and compare `docs/initialize-project-documentation`. Publishing or merging it is a separate action.

No release tags, GitHub Releases or new branches are created during this baseline task. Existing MIT licensing remains unchanged.

## Possible workflow after baseline merge

After the initial documentation PR is reviewed and merged, the maintainer may introduce `develop` for future integrated work. Research/feature topics may target it; reviewed release PRs may target `main`. This future convention is not current repository state. Prefer reviewed merges that preserve meaningful commit history. Release and patch steps require a separate reviewed artifact and authorization.

The [commit plan](commit-plan.md) gives version-based suggestions; the [roadmap](../01-overview/roadmap.md) owns exit criteria. Hardware tests and release publication are not inferred from documentation commits.
