# ADR-015: Search, Previews and Free Space

## Status

Accepted

## Context

The screens of the web app and the Android app ([#39](https://github.com/host39/fileso/issues/39)) search every share and device at once, show small pictures of images and videos, count what a folder holds and tell how full the disks are. The server had none of this.

## Decision

### Search Walks the Folders

The machine that holds a share walks it for each search and compares names. A search ends after 500 results or 10 seconds and says when it did not see everything. The app asks each share separately, so a slow or absent device only delays its own part. An index would be faster in very large shares, but files also change without Fileso, so it would need a watcher and could still be out of date.

### The Browser Draws the Previews

The page loads the file itself through a [link that opens only that file](./012-web-file-manager.md#links-instead-of-cookies) and draws a small picture of it. Decoders for images and video are a common source of vulnerabilities, and this way the server has none. Images above 15 MB keep their icon, and a video is only read as far as its first picture needs. The Android app previews only the phone's own files, to save mobile data.

### Free Space Belongs to Disks

Shares on one disk share its free space, so `GET /disks` lists disks with the shares on them instead of a number for each share. A caller sees only disks of shares it may use.

### A Name for the Server

`SERVER_NAME` is what the apps call the server. It is a setting like the shares, and no request can change it.

## Consequences

### Positive

- Nothing to build, store or keep up to date for search and previews.
- Devices answer the same requests as the server.

### Negative

- Searching a share with very many files can stop before the end. Searching in one folder goes further.
- Formats the browser cannot decode have no preview.
- Listing a folder also opens each folder in it to count its items.

## References

- [ADR-011: Devices](./011-devices.md)
- [ADR-012: Web File Manager](./012-web-file-manager.md)
