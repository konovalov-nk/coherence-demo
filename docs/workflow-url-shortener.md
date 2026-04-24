# URL shortener greenfield workflow (starter note)

This is the first concrete example workflow to validate the whole system.

## Proposed first product scope

- submit a URL
- get back a short URL
- opening the short URL redirects to original URL

## Initial proof set

### AC-1: create short URL successfully
Observed objects:
- rendered form / response payload
- `urls` table before/after

### AC-2: invalid input is rejected
Observed objects:
- UI/API validation output
- `urls` table unchanged

### AC-3: redirect works
Observed objects:
- redirect status / location
- browser final URL

## Success criteria for the tooling itself

- one spec recorded in SQLite
- three ACs linked to one plan each
- at least one plan executed by the browser runtime
- evidence bundle stored
- human can inspect run + approve/reject
- commits reference spec ID and AC IDs
