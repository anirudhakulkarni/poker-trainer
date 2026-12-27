# Live poker tells: Reddit threads read through the Wayback Machine

Compiled 2026-12-22. Scope: Reddit threads (r/poker, r/livepoker, r/pokerstrategy and other poker subreddits) read as archived snapshots on web.archive.org. Audience: live low-stakes NLHE cash ($1/$2, $1/$3) and home games.

Status: IN PROGRESS. Thread discovery and reading are running; sections below fill in as threads are parsed.

## Method

- Thread discovery: Wayback CDX API (`web.archive.org/cdx/search/cdx`) over `reddit.com/r/<sub>/comments/` and `old.reddit.com/r/<sub>/comments/`, filtered to thread slugs containing tell, tells, read, reads, shaking, nervous, stare, glance, hollywood, snap, physical, poker_face and similar words.
- Reading: for each thread, every archived snapshot was listed and the largest old.reddit.com snapshot fetched raw (`/web/<timestamp>id_/<url>`); if none existed, the largest www.reddit.com snapshot. Comments, authors and scores were parsed from the HTML with Python's standard library.
- Scores are the score shown at the snapshot time, not the final score. A snapshot taken a few hours after posting undercounts.
