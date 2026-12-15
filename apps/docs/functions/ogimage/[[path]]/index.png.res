open WebAPI

let loadGoogleFont = async (family: string) => {
  let url = `https://fonts.googleapis.com/css2?family=${family}`
  let css = await (await WebAPI.Fetch.fetch(url))->Response.text

  // this function should fail if we can't load the font
  let resource =
    css->String.match(/src: url\((.+)\) format\('(opentype|truetype)'\)/)->Option.getOrThrow
  let response = await WebAPI.Fetch.fetch(resource[1]->Option.getOrThrow->Option.getOrThrow)
  await response->Response.arrayBuffer
}

type assets
type env = {@as("ASSETS") assets: assets}
type context = {request: Request.t, params: {path: array<string>}, env: env}

@send external fetchAsset: (assets, string) => promise<Response.t> = "fetch"

let textResponse = (~status, message) => Response.fromString(message, ~init={status: status})

let parseUrl = url => {
  try {
    Some(URL.make(~url))
  } catch {
  | _ => None
  }
}

let normalizeText = value => value->String.trim->String.replaceAllRegExp(/\s+/g, " ")

let nonEmptyText = value => {
  let value = value->normalizeText
  value == "" ? None : Some(value)
}

let prefer = (primary, fallback) =>
  switch primary {
  | Some(_) => primary
  | None => fallback
  }

let firstCapture = (value, regexp) => {
  switch regexp->RegExp.exec(value) {
  | Some(result) =>
    let matches = result->RegExp.Result.matches
    switch matches[0] {
    | Some(Some(match)) => match->nonEmptyText
    | Some(None) | None => None
    }
  | None => None
  }
}

let decodeHtmlEntities = value =>
  value
  ->String.replaceAll("&amp;", "&")
  ->String.replaceAll("&quot;", "\"")
  ->String.replaceAll("&#39;", "'")
  ->String.replaceAll("&apos;", "'")
  ->String.replaceAll("&lt;", "<")
  ->String.replaceAll("&gt;", ">")

let extractMetaContent = (html, key) => {
  let escapedKey = key->RegExp.escape
  let regexp = RegExp.fromString(
    `<meta\\b(?=[^>]*(?:property|name)\\s*=\\s*["']${escapedKey}["'])(?=[^>]*content\\s*=\\s*["']([^"']*)["'])[^>]*>`,
    ~flags="i",
  )

  html->firstCapture(regexp)->Option.map(decodeHtmlEntities)
}

let extractTitle = html =>
  html
  ->firstCapture(RegExp.fromString("<title\\b[^>]*>([\\s\\S]*?)</title>", ~flags="i"))
  ->Option.map(decodeHtmlEntities)

let extractDocumentText = async response => {
  let html = await response->Response.text
  let title =
    prefer(
      html->extractMetaContent("og:title"),
      prefer(html->extractMetaContent("twitter:title"), html->extractTitle),
    )->Option.getOr("ReScript")
  let description =
    prefer(
      html->extractMetaContent("og:description"),
      prefer(
        html->extractMetaContent("twitter:description"),
        html->extractMetaContent("description"),
      ),
    )->Option.getOr("ReScript")

  (title, description, html->extractMetaContent("rescript-og-illustration"))
}

type nodeBuffer

@module("node:buffer") @scope("Buffer")
external bufferFrom: ArrayBuffer.t => nodeBuffer = "from"

@send external bufferToString: (nodeBuffer, string) => string = "toString"
@get external arrayBufferByteLength: ArrayBuffer.t => int = "byteLength"

// Only accept a published blog image from the same Pages asset binding.
let loadIllustration = async (~assets, ~origin, path) => {
  if !(/^\/blog\/[a-zA-Z0-9][a-zA-Z0-9_-]*\.(jpg|jpeg|png)$/->RegExp.test(path)) {
    None
  } else {
    try {
      let response = await assets->fetchAsset(origin ++ path)
      let contentType = response.headers->Headers.get("content-type")->Null.toOption
      switch contentType {
      | Some(("image/jpeg" | "image/png") as mime) if response.ok =>
        let bytes = await response->Response.arrayBuffer
        if bytes->arrayBufferByteLength > 262144 {
          None
        } else {
          let base64 = bytes->bufferFrom->bufferToString("base64")
          Some("data:" ++ mime ++ ";base64," ++ base64)
        }
      | _ => None
      }
    } catch {
    | _ => None
    }
  }
}

let splitPreviewText = (~title, ~description) => {
  let titleSegments = title->String.split("|")
  let descriptionSegments = description->String.split(".")

  let (subTitle, description) = switch titleSegments[1] {
  | Some(subTitle) => (Some(subTitle->normalizeText), description)
  | None =>
    switch descriptionSegments[1] {
    | Some(description) => (descriptionSegments[0]->Option.map(normalizeText), description)
    | None => (None, description)
    }
  }

  (titleSegments[0]->Option.getOr("")->normalizeText, subTitle, description->normalizeText)
}

let requestedUrl = (~searchParams, ~path) => {
  switch searchParams->URLSearchParams.get("url")->Null.toOption {
  | Some(url) => Some(url)
  | None => path[0]->Option.map(decodeURIComponent)
  }
}

let isHtmlResponse = (response: Response.t) =>
  response.headers
  ->Headers.get("content-type")
  ->Null.toOption
  ->Option.mapOr(false, contentType =>
    contentType->String.toLowerCase->String.includes("text/html")
  )

let renderImage = async (~assets, ~origin, ~targetOrigin, ~targetPathname, ~targetHref) => {
  if targetOrigin != origin {
    textResponse(~status=400, "Open Graph image URL must be same-origin")
  } else if targetPathname->String.startsWith("/ogimage/") {
    textResponse(~status=400, "Open Graph image URL cannot point at the image endpoint")
  } else {
    let pageResponse = try {
      Some(await assets->fetchAsset(targetHref))
    } catch {
    | _ => None
    }

    switch pageResponse {
    | None => textResponse(~status=502, "Could not fetch Open Graph image URL")
    | Some(pageResponse) if !pageResponse.ok =>
      textResponse(~status=pageResponse.status, "Could not fetch Open Graph image URL")
    | Some(pageResponse) =>
      switch pageResponse.url->parseUrl {
      | Some(responseUrl) if responseUrl.origin != origin =>
        textResponse(~status=400, "Fetched Open Graph image URL must be same-origin")
      | Some(_) | None =>
        if !(pageResponse->isHtmlResponse) {
          textResponse(~status=415, "Open Graph image URL must return an HTML document")
        } else {
          let (title, description, illustrationPath) = await pageResponse->extractDocumentText
          let illustration = switch illustrationPath {
          | Some(path) => await loadIllustration(~assets, ~origin, path)
          | None => None
          }
          let illustrated = illustration->Option.isSome
          let (title, subTitle, description) = splitPreviewText(~title, ~description)
          let subTitle = illustrated && subTitle == Some("ReScript Blog") ? None : subTitle
          let hasSubtitle = subTitle->Option.isSome

          let response = await Cloudflare.imageResponse(
            <div
              style={{
                width: "1200px",
                height: "630px",
                background: "#0B0D22",
                backgroundImage: "linear-gradient(45deg, #0B0D22 70%, #14162c)",
                color: "#efefef",
                display: "flex",
                flexDirection: "column",
                alignItems: "flex-start",
                textAlign: "left",
                position: "relative",
                padding: illustrated ? "0 60px 40px" : "0 60px",
                boxSizing: "border-box",
              }}
            >
              {switch illustration {
              | Some(src) =>
                <div
                  style={{
                    display: "flex",
                    flexDirection: "column",
                    alignItems: "flex-start",
                    width: "1080px",
                    flexGrow: "1",
                    minHeight: "0px",
                  }}
                >
                  <img
                    src="https://rescript-lang.org/brand/rescript-logo.svg"
                    style={{
                      width: "250px",
                      height: "60px",
                      marginTop: "38px",
                      objectFit: "contain",
                      flexShrink: "0",
                    }}
                  />
                  <div
                    style={{
                      display: "flex",
                      alignItems: "center",
                      justifyContent: "center",
                      flexGrow: "1",
                      flexShrink: "1",
                      minHeight: "0px",
                      width: "100%",
                      padding: "8px 0",
                      boxSizing: "border-box",
                    }}
                  >
                    <div
                      style={{
                        display: "flex",
                        alignItems: "center",
                        justifyContent: "center",
                        width: hasSubtitle ? "660px" : "840px",
                        height: hasSubtitle ? "176px" : "224px",
                        maxHeight: "100%",
                        overflow: "hidden",
                        borderRadius: "16px",
                      }}
                    >
                      <img
                        src
                        style={{
                          width: hasSubtitle ? "780px" : "990px",
                          height: hasSubtitle ? "176px" : "224px",
                          objectFit: "cover",
                          flexShrink: "0",
                        }}
                      />
                    </div>
                  </div>
                </div>
              | None =>
                <img
                  src="https://rescript-lang.org/brand/rescript-logo.svg"
                  style={{
                    maxWidth: "300px",
                    objectFit: "contain",
                    marginBottom: "10px",
                  }}
                />
              }}
              <h1
                style={illustrated
                  ? {
                      fontSize: "58px",
                      fontWeight: "600",
                      marginTop: "0px",
                      marginBottom: "10px",
                      lineHeight: "66px",
                      maxHeight: "132px",
                      flexShrink: "0",
                      maxWidth: "1080px",
                      overflow: "hidden",
                      wordBreak: "break-word",
                      fontFamily: "heading",
                    }
                  : {
                      fontSize: "64px",
                      fontWeight: "600",
                      marginBottom: "20px",
                      maxWidth: "996px",
                      fontFamily: "heading",
                      textWrap: "balance",
                    }}
              >
                {React.string(title)}
              </h1>
              {switch subTitle {
              | Some(subTitle) =>
                <h2
                  style={illustrated
                    ? {
                        fontSize: "32px",
                        fontWeight: "600",
                        marginTop: "8px",
                        marginBottom: "12px",
                        maxWidth: "1080px",
                        maxHeight: "38px",
                        flexShrink: "0",
                        lineHeight: "38px",
                        overflow: "hidden",
                        fontFamily: "heading",
                      }
                    : {
                        fontSize: "40px",
                        fontWeight: "600",
                        marginBottom: "20px",
                        maxWidth: "996px",
                        fontFamily: "heading",
                        textWrap: "balance",
                      }}
                >
                  {React.string(subTitle)}
                </h2>
              | None => React.null
              }}
              <hr
                style={{
                  borderTop: "2px solid #efefef",
                  width: "100%",
                }}
              />
              <p
                style={{
                  fontFamily: "text",
                  fontSize: illustrated ? "25px" : "28px",
                  lineHeight: illustrated ? "32px" : "36px",
                  opacity: "0.9",
                  // extra space since X wants to overlay the text
                  maxWidth: illustrated ? "1080px" : "900px",
                  maxHeight: illustrated ? "64px" : "108px",
                  flexShrink: illustrated ? "0" : "1",
                  overflow: illustrated ? "hidden" : "visible",
                  textWrap: "pretty",
                }}
              >
                {React.string(description)}
              </p>
            </div>,
            {
              height: 630,
              width: 1200,
              fonts: [
                {
                  data: await loadGoogleFont("Inter:opsz,wght@14..32,600&display=swap"),
                  name: "heading",
                  style: #normal,
                  weight: 600,
                },
                {
                  data: await loadGoogleFont("Inter:opsz,wght@14..32,400&display=swap"),
                  name: "text",
                  style: #normal,
                  weight: 400,
                },
              ],
            },
          )

          // Illustrated cards should pick up changes to the article or the template.
          if illustrationPath->Option.isSome {
            response.headers->Headers.set(~name="cache-control", ~value="public, max-age=3600")
          }
          response
        }
      }
    }
  }
}

@live
let onRequest = async ({request, params, env}: context) => {
  let requestUrl = URL.make(~url=request.url)

  switch requestedUrl(~searchParams=requestUrl.searchParams, ~path=params.path)->Option.flatMap(
    parseUrl,
  ) {
  | None => textResponse(~status=400, "Missing or invalid url")
  | Some(targetUrl) =>
    await renderImage(
      ~assets=env.assets,
      ~origin=requestUrl.origin,
      ~targetOrigin=targetUrl.origin,
      ~targetPathname=targetUrl.pathname,
      ~targetHref=targetUrl.href,
    )
  }
}
