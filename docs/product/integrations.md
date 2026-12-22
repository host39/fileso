# Later Integrations

Which clouds and desktop plugins to add after the first version, and in which order ([#13](https://github.com/host39/fileso/issues/13)). Nothing here is scheduled. Each one gets its own issue when the owner picks it. External facts are from December 2026, so check the linked pages again before building.

## Order

| Priority | Integration | Why here |
| --- | --- | --- |
| 1 | Nextcloud | Self-hosted like Fileso, and WebDAV already covers most of it |
| 2 | OneDrive | An open API with resumable uploads, but needs an app registration at Microsoft |
| 3 | Google Drive | Access to a whole drive needs Google's review, or a setup by each owner |
| None | Windows and macOS plugins | Both systems can already open WebDAV. Out of scope in the requirements |

## Nextcloud

- **Works without new code** through the WebDAV connections of the Android app ([#8](https://github.com/host39/fileso/issues/8)): address `https://<server>/remote.php/dav/files/<user>/` and an app password.
- **Worth adding** is Nextcloud's [chunked upload](https://docs.nextcloud.com/server/stable/developer_manual/client_apis/WebDAV/chunking.html), because plain WebDAV cannot resume. Parts are 5 MB to 5 GB, and an unfinished upload is removed after 24 hours without activity. Signing in through the browser instead of typing an app password is a second, smaller step.
- **Size:** small. No registration, no review.

## OneDrive

- Files are reached through Microsoft Graph. [Upload sessions](https://learn.microsoft.com/graph/api/driveitem-createuploadsession) take a file in parts that are a multiple of 320 KiB and below 60 MiB, in order, and can continue after a dropped connection. That fits Fileso's own transfers.
- It needs an application registered at Microsoft, whose identifier would ship with Fileso or come from the owner's settings.
- **Size:** medium. A new kind of storage next to WebDAV, plus OAuth sign-in and refresh.

## Google Drive

- A file manager needs the whole drive. Google counts that as a [restricted scope](https://developers.google.com/workspace/drive/api/guides/api-specific-auth), which means a review, and a security assessment when a server stores or passes on the data. The scope without a review, `drive.file`, shows only files that someone picked for the app, which is no file manager.
- Each owner could register an own application instead. Sign-in then may expire after seven days while the application is in Google's testing state.
- Google's own documents have no size or bytes and must be exported.
- **Size:** medium to large, mostly for reasons outside the code.

## Windows and macOS

- Both can open the WebDAV address of a server, built in or with a common tool, which covers occasional use.
- A real plugin would be a sync engine: the [Cloud Files API](https://learn.microsoft.com/windows/win32/cfapi/cloud-files-api-portal) on Windows, a File Provider extension on macOS. Each is a program of its own to build, sign and support, and the requirements exclude new explorers there.

## Rules for All of Them

- An integration is another storage behind the same interface as local files, so screens, transfers and permissions stay the same.
- Tokens and passwords stay on the device that uses them. Synchronizing them needs end-to-end encryption and a decision of its own.
- Fileso does not send files of one cloud through a third party.
