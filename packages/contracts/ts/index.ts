// Zod schemas for the API contracts. The Rust structs in `packages/contracts/src/` are the source
// of truth: `make contracts` regenerates the types in `ts/generated/`, and each schema below must
// satisfy its generated type, so drift fails `pnpm type-check`.

import type { CopyResult } from "@contracts/generated/CopyResult";
import type { CreateFolderRequest } from "@contracts/generated/CreateFolderRequest";
import type { DeviceDto } from "@contracts/generated/DeviceDto";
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
import type { PlaceDto } from "@contracts/generated/PlaceDto";
import type { ReadyResponse } from "@contracts/generated/ReadyResponse";
import type { RegisterDeviceRequest } from "@contracts/generated/RegisterDeviceRequest";
import type { RegisteredDevice } from "@contracts/generated/RegisteredDevice";
import type { ShareAccess } from "@contracts/generated/ShareAccess";
import type { ShareDto } from "@contracts/generated/ShareDto";
import type { StorageDto } from "@contracts/generated/StorageDto";
import type { TransferRequest } from "@contracts/generated/TransferRequest";
import type { UploadDto } from "@contracts/generated/UploadDto";
import type { UploadProblem } from "@contracts/generated/UploadProblem";
import type { UploadStatus } from "@contracts/generated/UploadStatus";
import { z } from "zod";

export type { CopyResult } from "@contracts/generated/CopyResult";
export type { CreateFolderRequest } from "@contracts/generated/CreateFolderRequest";
export type { DetailsResponse } from "@contracts/generated/DetailsResponse";
export type { DeviceDto } from "@contracts/generated/DeviceDto";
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
export type { PlaceDto } from "@contracts/generated/PlaceDto";
export type { ReadyResponse } from "@contracts/generated/ReadyResponse";
export type { RegisterDeviceRequest } from "@contracts/generated/RegisterDeviceRequest";
export type { RegisteredDevice } from "@contracts/generated/RegisteredDevice";
export type { ShareAccess } from "@contracts/generated/ShareAccess";
export type { ShareDto } from "@contracts/generated/ShareDto";
export type { StorageDto } from "@contracts/generated/StorageDto";
export type { TransferRequest } from "@contracts/generated/TransferRequest";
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
  size: z.number().int().nonnegative(),
  modifiedAt: z.iso.datetime().nullable(),
  revision: z.string(),
}) satisfies z.ZodType<EntryDto>;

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

export const deviceSchema = z.object({
  id: z.uuid(),
  name: z.string(),
  online: z.boolean(),
  createdAt: z.iso.datetime(),
  seenAt: z.iso.datetime().nullable(),
}) satisfies z.ZodType<DeviceDto>;

export const registerDeviceRequestSchema = z.object({
  name: z.string().trim().min(1).max(64),
}) satisfies z.ZodType<RegisterDeviceRequest>;

export const registeredDeviceSchema = z.object({
  device: deviceSchema,
  key: z.string(),
}) satisfies z.ZodType<RegisteredDevice>;
