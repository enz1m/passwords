# Passwords contributor notes

Read README.md and SECURITY.md. Keep vault and backup work off the UI thread.
Use synthetic records and disposable keyrings for tests. Keep shared record
validation and transaction handling identical in both clients. Run formatting,
Clippy and the locked test suite before submitting changes.
