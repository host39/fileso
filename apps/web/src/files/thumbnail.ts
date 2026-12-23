// Small pictures of images and videos, drawn by the browser. The server sends only the files
// themselves, so it needs no decoders for them.

const WIDTH = 480;
/** Larger images take too long just for a small picture. Of a video only the start is read. */
const MOST_BYTES = 15_000_000;
const PATIENCE_MS = 20_000;
/** Browsers open six connections to a server, and the rest of the page needs some too. */
const AT_ONCE = 3;

let busy = 0;
const queue: (() => void)[] = [];

export function hasThumbnail(family: string, opens: boolean, size: number): boolean {
  return opens && (family === "video" || (family === "image" && size <= MOST_BYTES));
}

/** A picture of the file at `url`, as the address of an image. */
export async function makeThumbnail(url: string, family: string): Promise<string> {
  if (busy >= AT_ONCE) await new Promise<void>((resolve) => queue.push(resolve));
  busy += 1;
  try {
    return await (family === "video" ? ofVideo(url) : ofImage(url));
  } finally {
    busy -= 1;
    queue.shift()?.();
  }
}

/** Waits for `done`, but not forever. */
function event(target: HTMLElement, done: string): Promise<void> {
  return new Promise((resolve, reject) => {
    const fail = () => reject(new Error("The file has no picture."));
    const timer = setTimeout(fail, PATIENCE_MS);
    const finish = (act: () => void) => () => {
      clearTimeout(timer);
      act();
    };
    target.addEventListener(done, finish(resolve), { once: true });
    target.addEventListener("error", finish(fail), { once: true });
  });
}

async function ofImage(url: string): Promise<string> {
  const image = new Image();
  // The app on a phone loads from another origin, whose pictures a canvas gives back only then.
  image.crossOrigin = "anonymous";
  const loaded = event(image, "load");
  image.src = url;
  await loaded;
  return draw(image, image.naturalWidth, image.naturalHeight);
}

async function ofVideo(url: string): Promise<string> {
  const video = document.createElement("video");
  video.crossOrigin = "anonymous";
  video.muted = true;
  video.preload = "metadata";
  try {
    const known = event(video, "loadedmetadata");
    video.src = url;
    await known;
    const ready = event(video, "seeked");
    // Many videos start with a black frame.
    video.currentTime = Math.min(2, video.duration / 10 || 0);
    await ready;
    return draw(video, video.videoWidth, video.videoHeight);
  } finally {
    // Ends the connection.
    video.removeAttribute("src");
    video.load();
  }
}

function draw(source: CanvasImageSource, width: number, height: number): string {
  const canvas = document.createElement("canvas");
  const scale = Math.min(1, WIDTH / width);
  canvas.width = Math.round(width * scale);
  canvas.height = Math.round(height * scale);
  const context = canvas.getContext("2d");
  if (!context || !canvas.width || !canvas.height) throw new Error("The file has no picture.");
  context.drawImage(source, 0, 0, canvas.width, canvas.height);
  return canvas.toDataURL("image/webp", 0.8);
}
