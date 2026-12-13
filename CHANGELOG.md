## 0.2.4 / 2026-12-13
* Allow filtering index listing
* Add a clone URL to loading screen
* Performance improvements through better lazy-loading
* Update upstream xdiff code
* Upgrade to jiff 1.0; bump other dependencies per `cargo audit`
* Specially render LFS pointer files

## 0.2.3 / 2026-12-02

* Performance improvements through better caching
* Prepare for making it easier to have custom themes
* Enable syntax highlighting with a (temporarily) forked giallo 
* Add an "Install WEBCAT" banner
* Bump Rust to 1.100.1

## 0.2.2 / 2026-09-29

Internal/architecture:
* Set X-Webcat-Version header via .htaccess
* Bump Rust to 1.98.1

## 0.2.1 / 2026-09-29

* Support downloading snapshots in Git bundle format
* Allow importing bundles to prefill IndexedDB
* Set max-width on rendered text
* Re-enable SRI now that webcat 3.0.0 has been released

Blame view:
* Support selecting lines
* Load commit details

Compatibility:
* Support parsing many Forgejo URLs
* Support parsing many cgit URLs

## 0.2.0 / 2026-08-24

* Make README the default view; render markdown files
* Support downloading snapshots (tarballs)
* Support downloading patches of commits
* Rebrand as "gib", aka git-in-browser
* Add WEBCAT support and signed releases
* Display git notes
* Rewrite names and email addresses per `.mailmap`
* Support blame

Viewing individual commits/diffs:
* Don't display garbage diffs of binary files
* Link SHA1s in commit messages
* Correctly indicate file mode changes
* Fix showing diff for initial commit
* Add controls to adjust context or switch to a side-by-side diff

Viewing files:
* Render JPG, PNG, GIF images
* Optionally render SVGs and markdown files
* Add link to download a file

Viewing log:
* Allow expanding commit messages to see them in their entirety

Viewing trees:
* Better indicate submodules and symlinks
* Add "log" and "blame" links for each item

Repository index (landing page):
* Show tabs, allow access to "about" menu

Storage:
* Don't split IndexedDB storage by repository name; allows for serving multiple copies of a repository under different names

Internal/architecture:
* Use commit-graph if available for faster lookups
* Use yew to render everything instead of static templates; lazy-load in some places
* Add differential test suite to verify behavior against `git` CLI
* Implement browser testing
* Refactor into individual `gib-*` crates, after gitoxide
* Add overall ARCHITECTURE.md
* Implement SHA-1 integrity checks when writing objects
* Use cargo-cooldown, set to 7 days
* Use git's xdiff library for diffs, patches and blame instead of similar crate
* Pin to specific rust-toolchain.toml

## 0.1.0 / 2026-06-14

* Initial release
