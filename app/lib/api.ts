import { getElectronAPI, type ApiRequestOptions } from "./electron";

function reportApiActivity(): void {
  if (typeof window !== "undefined") {
    window.dispatchEvent(new Event("keybox-api-activity"));
  }
}

/** Send desktop API calls through Electron so the session token stays in the main process. */
export async function apiFetch(
  url: string,
  options: ApiRequestOptions = {},
): Promise<Response> {
  const bridge = getElectronAPI();

  if (!bridge?.apiRequest) {
    // Next.js handles the API route; only Electron can add the per-launch token.
    const response = await fetch(url, options);
    reportApiActivity();
    return response;
  }

  const response = await bridge.apiRequest(url, options);
  reportApiActivity();
  return new Response(response.body, {
    status: response.status,
    headers: response.contentType
      ? { "Content-Type": response.contentType }
      : undefined,
  });
}

/** Preserve API errors even when a local service returns plain text or HTML. */
export async function readApiResponse(
  response: Response,
): Promise<Record<string, unknown>> {
  const body = await response.text();
  try {
    const data: unknown = JSON.parse(body);
    return data && typeof data === "object"
      ? (data as Record<string, unknown>)
      : { detail: String(data) };
  } catch {
    return { detail: body || `Server returned HTTP ${response.status}` };
  }
}
