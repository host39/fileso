# Fileso Idea

## The Product

Fileso makes an operator's own files accessible on a phone, in a browser and from compatible Linux desktop file managers. Transfers of large files should survive ordinary interruptions. Local phone storage remains useful without an account or server.

## Who Uses It

- An Android user browses local storage or connects to home and remote file services.
- A server administrator chooses directories, permission ceilings, eligible local networks and trusted proxy settings.
- A device owner chooses which folders the device offers and can revoke its enrollment.
- A permitted local-network guest or scoped administrator token can use only the access allocated to it.

## User Journeys

1. Browse a permitted directory and inspect, preview, move or copy entries where allowed.
2. Resume a large transfer and resolve a conflict without resending the complete file.
3. Add a personal device without opening its filesystem, then explicitly select any folders to share.
4. Use WebDAV or Android protocol connectors where the user's existing storage supports them.

## Boundaries

Keep remote shares separate from local phone permissions. A read-only folder stays read-only even for an administrator. A device being offline must not prevent use of other sources. Fileso is a personal file manager. Public publishing and shared team workspaces are outside its scope.

See [Features](FEATURE.md) for precise behavior and [the companion document](ARCHITECTURE.md) for its context.
