# Large Transfers

Every transfer can break off and go on later. Nothing half-finished ever shows up in a share.

## Downloads

`GET /api/shares/{share}/content?path=...` answers with an `ETag`. To continue after a break, ask for the rest:

```http
Range: bytes=<received>-
If-Range: <the ETag of the first answer>
```

`206` brings the rest. `200` brings the whole file again, because it changed meanwhile: throw the first half away.

A browser cannot send an `Authorization` header when it saves a file or plays a video. `POST /api/downloads` with `device` (an id or `null`), `share` and `path` answers with a `url` that works without one. The link opens this one file for reading, for 12 hours or until its owner signs out. Whoever has the link can use it, so do not pass it on.

## Uploads

Uploads speak [tus 1.0](https://tus.io/protocols/resumable-upload) with the `creation`, `expiration` and `termination` extensions, so existing tus clients work.

| Step | Request |
| --- | --- |
| Start | `POST /api/uploads` with `Upload-Length` and `Upload-Metadata`. `Location` names the upload |
| Send | `PATCH <location>` with `Upload-Offset` and `Content-Type: application/offset+octet-stream` |
| Go on after a break | `HEAD <location>`, then `PATCH` from the `Upload-Offset` it returns |
| Give up | `DELETE <location>` |

`Upload-Metadata` needs `share` and `path`. Add `overwrite` with the value `true` to replace a file, and `revision` to replace it only while it still has that [revision](./adr/007-file-server.md#complete-or-absent).

A file that would not fit, a taken name and a read-only share are refused at the start, before any byte is sent.

Small files can use a single `PUT /api/shares/{share}/content?path=...` instead. It cannot be resumed.

### Progress and Problems

`GET /api/uploads` lists unfinished uploads and those that finished in the last day. `status` says what each one needs:

| Status | Meaning | What to do |
| --- | --- | --- |
| `receiving` | `received` of `size` bytes are safe on disk | Go on sending |
| `blocked` | Every byte arrived, but the file could not take its place. `problem` says why, for example `ENTRY_EXISTS` | `POST /api/uploads/{id}/finish` with another `path` or `"overwrite": true`. Nothing is sent again |
| `finished` | The file is stored | Nothing |

`404` for an upload means that its bytes are gone. Start again.

### Rules

- A new request for an upload ends an older one that is still open. A phone that changed networks does not wait for its dead connection.
- An unfinished upload is deleted after seven days without a new byte.
- A caller without an account sees only the uploads started from its own address. An address that changes loses them.

After a crash of the server at most the last 16 MiB have to be sent again. The hidden file `.fileso-part-<id>` in the destination folder holds what arrived.
