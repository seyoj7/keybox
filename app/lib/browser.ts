/** Defer decoration until the browser has time to spare, with a bounded wait. */
export function scheduleIdleWork(callback: () => void): () => void {
  if (typeof window.requestIdleCallback === "function") {
    const id = window.requestIdleCallback(callback, { timeout: 1_500 });
    return () => window.cancelIdleCallback(id);
  }

  const id = window.setTimeout(callback, 150);
  return () => window.clearTimeout(id);
}

/** Read an image and constrain its longest side without enlarging small icons. */
export function readIconFile(file: File, maxSize = 128): Promise<string | null> {
  if (!file.type.startsWith("image/")) return Promise.resolve(null);

  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () =>
      reject(reader.error || new Error("Unable to read image."));
    reader.onload = () => {
      const source = reader.result;
      if (typeof source !== "string") return resolve(null);

      const image = new Image();
      image.onerror = () => reject(new Error("Unable to decode image."));
      image.onload = () => {
        try {
          const scale = Math.min(1, maxSize / Math.max(image.width, image.height));
          const canvas = document.createElement("canvas");
          canvas.width = Math.round(image.width * scale);
          canvas.height = Math.round(image.height * scale);
          const context = canvas.getContext("2d");
          if (!context) return resolve(source);

          context.drawImage(image, 0, 0, canvas.width, canvas.height);
          resolve(
            canvas.toDataURL(
              file.type.includes("png") ? "image/png" : "image/jpeg",
              0.9,
            ),
          );
        } catch (error) {
          reject(error);
        }
      };
      image.src = source;
    };
    reader.readAsDataURL(file);
  });
}
