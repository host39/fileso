// Zod schemas for the API contracts. The Rust structs in `packages/contracts/src/` are the source
// of truth: `make contracts` regenerates the types in `ts/generated/`, and each schema below must
// satisfy its generated type, so drift fails `pnpm type-check`.

import type { ConnectionDto } from "@contracts/generated/ConnectionDto";
import type { ConnectionKind } from "@contracts/generated/ConnectionKind";
import type { ConnectionRequest } from "@contracts/generated/ConnectionRequest";
import type { CopyResult } from "@contracts/generated/CopyResult";
import type { CreateFolderRequest } from "@contracts/generated/CreateFolderRequest";
import type { DeviceDto } from "@contracts/generated/DeviceDto";
import type { DeviceKind } from "@contracts/generated/DeviceKind";
import type { DiskDto } from "@contracts/generated/DiskDto";
import type { DownloadLink } from "@contracts/generated/DownloadLink";
import type { DownloadRequest } from "@contracts/generated/DownloadRequest";
import type { EntryDto } from "@contracts/generated/EntryDto";
import type { EntryType } from "@contracts/generated/EntryType";
import type { ErrorResponse } from "@contracts/generated/ErrorResponse";
import type { FinishUploadRequest } from "@contracts/generated/FinishUploadRequest";
import type { FoundEntry } from "@contracts/generated/FoundEntry";
import type { Group } from "@contracts/generated/Group";
import type { GroupSummary } from "@contracts/generated/GroupSummary";
import type { HealthResponse } from "@contracts/generated/HealthResponse";
import type { LocationDto } from "@contracts/generated/LocationDto";
import type { PasswordRequest } from "@contracts/generated/PasswordRequest";
import type { PlaceDto } from "@contracts/generated/PlaceDto";
import type { ReadyResponse } from "@contracts/generated/ReadyResponse";
import type { RegisterDeviceRequest } from "@contracts/generated/RegisterDeviceRequest";
import type { RegisteredDevice } from "@contracts/generated/RegisteredDevice";
import type { SearchResult } from "@contracts/generated/SearchResult";
import type { ServerDto } from "@contracts/generated/ServerDto";
import type { ServerShareDto } from "@contracts/generated/ServerShareDto";
import type { SettleTransferRequest } from "@contracts/generated/SettleTransferRequest";
import type { ShareAccess } from "@contracts/generated/ShareAccess";
import type { ShareDto } from "@contracts/generated/ShareDto";
import type { SharedFolder } from "@contracts/generated/SharedFolder";
import type { Sharing } from "@contracts/generated/Sharing";
import type { SharingStatus } from "@contracts/generated/SharingStatus";
import type { StartTransferRequest } from "@contracts/generated/StartTransferRequest";
import type { StorageDto } from "@contracts/generated/StorageDto";
import type { TransferDto } from "@contracts/generated/TransferDto";
import type { TransferRequest } from "@contracts/generated/TransferRequest";
import type { TransferState } from "@contracts/generated/TransferState";
import type { UploadDto } from "@contracts/generated/UploadDto";
import type { UploadProblem } from "@contracts/generated/UploadProblem";
import type { UploadStatus } from "@contracts/generated/UploadStatus";
import { z } from "zod";

export type { ConnectionDto } from "@contracts/generated/ConnectionDto";
export type { ConnectionKind } from "@contracts/generated/ConnectionKind";
export type { ConnectionRequest } from "@contracts/generated/ConnectionRequest";
export type { CopyResult } from "@contracts/generated/CopyResult";
export type { CreateFolderRequest } from "@contracts/generated/CreateFolderRequest";
export type { DetailsResponse } from "@contracts/generated/DetailsResponse";
export type { DeviceDto } from "@contracts/generated/DeviceDto";
export type { DeviceKind } from "@contracts/generated/DeviceKind";
export type { DiskDto } from "@contracts/generated/DiskDto";
export type { DownloadLink } from "@contracts/generated/DownloadLink";
export type { DownloadRequest } from "@contracts/generated/DownloadRequest";
export type { EntryDto } from "@contracts/generated/EntryDto";
export type { EntryType } from "@contracts/generated/EntryType";
export type { ErrorResponse } from "@contracts/generated/ErrorResponse";
export type { FinishUploadRequest } from "@contracts/generated/FinishUploadRequest";
export type { FoundEntry } from "@contracts/generated/FoundEntry";
export type { Group } from "@contracts/generated/Group";
export type { GroupSummary } from "@contracts/generated/GroupSummary";
export type { HealthResponse } from "@contracts/generated/HealthResponse";
export type { ListResponse } from "@contracts/generated/ListResponse";
export type { LocationDto } from "@contracts/generated/LocationDto";
export type { PasswordRequest } from "@contracts/generated/PasswordRequest";
export type { PlaceDto } from "@contracts/generated/PlaceDto";
export type { ReadyResponse } from "@contracts/generated/ReadyResponse";
export type { RegisterDeviceRequest } from "@contracts/generated/RegisterDeviceRequest";
export type { RegisteredDevice } from "@contracts/generated/RegisteredDevice";
export type { SearchResult } from "@contracts/generated/SearchResult";
export type { ServerDto } from "@contracts/generated/ServerDto";
export type { ServerShareDto } from "@contracts/generated/ServerShareDto";
export type { SettleTransferRequest } from "@contracts/generated/SettleTransferRequest";
export type { ShareAccess } from "@contracts/generated/ShareAccess";
export type { ShareDto } from "@contracts/generated/ShareDto";
export type { SharedFolder } from "@contracts/generated/SharedFolder";
export type { Sharing } from "@contracts/generated/Sharing";
export type { SharingStatus } from "@contracts/generated/SharingStatus";
export type { StartTransferRequest } from "@contracts/generated/StartTransferRequest";
export type { StorageDto } from "@contracts/generated/StorageDto";
export type { TransferDto } from "@contracts/generated/TransferDto";
export type { TransferRequest } from "@contracts/generated/TransferRequest";
export type { TransferState } from "@contracts/generated/TransferState";
export type { UploadDto } from "@contracts/generated/UploadDto";
export type { UploadProblem } from "@contracts/generated/UploadProblem";
export type { UploadStatus } from "@contracts/generated/UploadStatus";
// Accounts, sessions and access tokens come from rsauth. `@rsauth/contracts` is pinned to the
// commit of the `rsauth` crate: change both together. The envelopes below replace its own.
export * from "@rsauth/contracts";

export const REQUEST_ID_HEADER = "X-Request-Id";

export const healthResponseSchema = z.object({
  status: z.string(),
}) satisfies z.ZodType<HealthResponse>;

export const readyResponseSchema = z.object({
  status: z.string(),
  database: z.string(),
}) satisfies z.ZodType<ReadyResponse>;

export const errorResponseSchema = z.object({
  error: z.string(),
  code: z.string().optional(),
  field: z.string().optional(),
  details: z.record(z.string(), z.json()).optional(),
  requestId: z.string().optional(),
}) satisfies z.ZodType<ErrorResponse>;

/** `{ items, total }` list envelope around `item`. */
export function listResponseSchema<T extends z.ZodType>(item: T) {
  return z.object({
    items: z.array(item),
    total: z.number().int().nonnegative(),
  });
}

/** `{ data }` details envelope around `data`. Pass `schema.nullable()` when absence is valid. */
export function detailsResponseSchema<T extends z.ZodType>(data: T) {
  return z.object({ data });
}

export const shareAccessSchema = z.enum([
  "read_only",
  "read_write",
]) satisfies z.ZodType<ShareAccess>;

export const shareSchema = z.object({
  name: z.string(),
  access: shareAccessSchema,
}) satisfies z.ZodType<ShareDto>;

export const entryTypeSchema = z.enum(["file", "folder", "other"]) satisfies z.ZodType<EntryType>;

export const entrySchema = z.object({
  name: z.string(),
  path: z.string(),
  kind: entryTypeSchema,
  isLink: z.boolean(),
  size: z.number().int().nonnegative(),
  items: z.number().int().nonnegative().nullable(),
  modifiedAt: z.iso.datetime().nullable(),
  revision: z.string(),
}) satisfies z.ZodType<EntryDto>;

export const searchResultSchema = z.object({
  items: z.array(entrySchema),
  complete: z.boolean(),
}) satisfies z.ZodType<SearchResult>;

export const diskSchema = z.object({
  shares: z.array(z.string()),
  size: z.number().nonnegative(),
  free: z.number().nonnegative(),
}) satisfies z.ZodType<DiskDto>;

export const serverShareSchema = z.object({
  name: z.string(),
  access: shareAccessSchema,
  folder: z.string(),
  networks: z.array(z.string()),
}) satisfies z.ZodType<ServerShareDto>;

export const serverSchema = z.object({
  name: z.string(),
  uploadsKeptDays: z.number().int().nonnegative(),
  shares: z.array(serverShareSchema),
}) satisfies z.ZodType<ServerDto>;

export const createFolderRequestSchema = z.object({
  path: z.string(),
}) satisfies z.ZodType<CreateFolderRequest>;

export const placeSchema = z.object({
  share: z.string(),
  path: z.string(),
}) satisfies z.ZodType<PlaceDto>;

export const transferRequestSchema = z.object({
  source: placeSchema,
  target: placeSchema,
  overwrite: z.boolean(),
}) satisfies z.ZodType<TransferRequest>;

export const copyResultSchema = z.object({
  entry: entrySchema,
  skipped: z.number().int().nonnegative(),
}) satisfies z.ZodType<CopyResult>;

export const storageSchema = z.object({
  share: z.string(),
  name: z.string(),
  removable: z.boolean(),
  size: z.number(),
  free: z.number(),
}) satisfies z.ZodType<StorageDto>;

export const groupSchema = z.enum([
  "all",
  "images",
  "videos",
  "music",
  "documents",
  "downloads",
  "large_files",
  "old_downloads",
  "installers",
  "empty_folders",
]) satisfies z.ZodType<Group>;

export const groupSummarySchema = z.object({
  group: groupSchema,
  count: z.number().int().nonnegative(),
  size: z.number().nonnegative(),
}) satisfies z.ZodType<GroupSummary>;

export const foundEntrySchema = z.object({
  share: z.string(),
  entry: entrySchema,
}) satisfies z.ZodType<FoundEntry>;

export const uploadStatusSchema = z.enum([
  "receiving",
  "blocked",
  "finished",
]) satisfies z.ZodType<UploadStatus>;

export const uploadProblemSchema = z.object({
  code: z.string(),
  message: z.string(),
}) satisfies z.ZodType<UploadProblem>;

export const uploadSchema = z.object({
  id: z.uuid(),
  share: z.string(),
  path: z.string(),
  size: z.number().int().nonnegative(),
  received: z.number().int().nonnegative(),
  status: uploadStatusSchema,
  problem: uploadProblemSchema.nullable(),
  expiresAt: z.iso.datetime(),
}) satisfies z.ZodType<UploadDto>;

export const finishUploadRequestSchema = z.object({
  path: z.string(),
  overwrite: z.boolean(),
}) satisfies z.ZodType<FinishUploadRequest>;

export const downloadRequestSchema = z.object({
  device: z.uuid().nullable(),
  share: z.string(),
  path: z.string(),
}) satisfies z.ZodType<DownloadRequest>;

export const downloadLinkSchema = z.object({
  url: z.string().startsWith("/api/"),
}) satisfies z.ZodType<DownloadLink>;

export const deviceKindSchema = z.enum([
  "desktop",
  "laptop",
  "phone",
  "server",
]) satisfies z.ZodType<DeviceKind>;

export const deviceSchema = z.object({
  id: z.uuid(),
  name: z.string(),
  kind: deviceKindSchema,
  online: z.boolean(),
  createdAt: z.iso.datetime(),
  seenAt: z.iso.datetime().nullable(),
}) satisfies z.ZodType<DeviceDto>;

export const registerDeviceRequestSchema = z.object({
  name: z.string().trim().min(1).max(64),
  kind: deviceKindSchema,
}) satisfies z.ZodType<RegisterDeviceRequest>;

export const registeredDeviceSchema = z.object({
  device: deviceSchema,
  key: z.string(),
}) satisfies z.ZodType<RegisteredDevice>;

export const connectionKindSchema = z.enum([
  "fileso",
  "smb",
  "sftp",
  "ftp",
  "webdav",
]) satisfies z.ZodType<ConnectionKind>;

export const connectionSchema = z.object({
  id: z.uuid(),
  kind: connectionKindSchema,
  name: z.string(),
  address: z.string(),
  port: z.number().int().nullable(),
  folder: z.string(),
  user: z.string(),
  encrypted: z.boolean(),
  savesPassword: z.boolean(),
  locked: z.boolean(),
}) satisfies z.ZodType<ConnectionDto>;

export const connectionRequestSchema = z.object({
  kind: connectionKindSchema,
  name: z.string().trim().min(1).max(64),
  address: z.string().min(1),
  port: z.number().int().min(1).max(65535).nullable(),
  folder: z.string(),
  user: z.string(),
  password: z.string().nullable(),
  encrypted: z.boolean(),
  savesPassword: z.boolean(),
  fingerprint: z.string().nullable(),
}) satisfies z.ZodType<ConnectionRequest>;

export const passwordRequestSchema = z.object({
  password: z.string().min(1),
}) satisfies z.ZodType<PasswordRequest>;

export const sharedFolderSchema = z.object({
  share: z.string(),
  path: z.string(),
  access: shareAccessSchema,
}) satisfies z.ZodType<SharedFolder>;

export const sharingSchema = z.object({
  enabled: z.boolean(),
  connection: z.string().nullable(),
  name: z.string(),
  folders: z.array(sharedFolderSchema),
}) satisfies z.ZodType<Sharing>;

export const sharingStatusSchema = z.object({
  sharing: sharingSchema,
  device: z.string().nullable(),
}) satisfies z.ZodType<SharingStatus>;

export const locationSchema = z.object({
  device: z.string().nullable(),
  share: z.string(),
  path: z.string(),
}) satisfies z.ZodType<LocationDto>;

export const startTransferRequestSchema = z.object({
  source: locationSchema,
  target: locationSchema,
  moves: z.boolean(),
  overwrite: z.boolean(),
}) satisfies z.ZodType<StartTransferRequest>;

export const transferStateSchema = z.enum([
  "waiting",
  "running",
  "paused",
  "failed",
  "taken",
  "finished",
]) satisfies z.ZodType<TransferState>;

export const transferSchema = z.object({
  id: z.string(),
  source: locationSchema,
  target: locationSchema,
  moves: z.boolean(),
  size: z.number().int().nonnegative(),
  sent: z.number().int().nonnegative(),
  speed: z.number().nonnegative(),
  state: transferStateSchema,
  message: z.string().nullable(),
  finishedAt: z.iso.datetime().nullable(),
}) satisfies z.ZodType<TransferDto>;

export const settleTransferRequestSchema = z.object({
  overwrite: z.boolean(),
}) satisfies z.ZodType<SettleTransferRequest>;
