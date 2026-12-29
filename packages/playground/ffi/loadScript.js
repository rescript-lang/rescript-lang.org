const isBrowser =
  typeof window !== "undefined" && typeof window.document !== "undefined";

export default function loadScript(src, onSuccess, onError) {
  if (!isBrowser) return;

  let scriptEl;
  let cleanup;
  let cancelled = false;

  function attempt(url, retried) {
    scriptEl = document.createElement("script");
    scriptEl.setAttribute("src", url);
    // Keep the logical URL so compiler switching also removes retried scripts.
    scriptEl.dataset.playgroundSrc = src;
    const onLoad = () => {
      cleanup();
      if (!cancelled) onSuccess();
    };
    const onFailure = (error) => {
      cleanup();
      scriptEl.remove();
      if (cancelled) return;
      if (!retried) {
        // Negative edge-cache entries can outlive a deployment. Retry once
        // only after an actual load failure, with a fresh query cache key.
        const retryUrl = new URL(src, document.baseURI);
        retryUrl.searchParams.set("playground-retry", String(Date.now()));
        attempt(retryUrl.href, true);
      } else {
        onError(error);
      }
    };
    cleanup = () => {
      scriptEl.removeEventListener("load", onLoad);
      scriptEl.removeEventListener("error", onFailure);
    };
    scriptEl.addEventListener("load", onLoad);
    scriptEl.addEventListener("error", onFailure);
    document.body.appendChild(scriptEl);
  }

  attempt(src, false);
  return () => {
    cancelled = true;
    cleanup();
  };
}

export function removeScript(src) {
  const existing = document.body.querySelectorAll(
    "script[data-playground-src]",
  );
  existing.forEach((el) => {
    if (el.dataset.playgroundSrc === src) el.remove();
  });
}
