@react.component
let make = (
  ~siteName="ReScript Documentation",
  ~keywords: array<string>=[],
  ~description="The ReScript language and ecosystem docs",
  /*
   * canonical: Set a canonical URL pointing to the original content.
   */
  ~canonical=?,
  ~title=?,
  ~ogLocale="en_US",
  ~ogSiteName=siteName,
  ~ogDescription=?,
  ~ogTitle=?,
  ~ogImage=?,
  ~ogIllustration=?,
) => {
  let location = ReactRouter.useLocation()
  let search = location.search->Option.getOr("")
  let currentUrl = Util.Url.makeAbsoluteUrl((location.pathname :> string) ++ (search :> string))
  let pageUrl = switch canonical {
  | Some("") | None => currentUrl
  | Some(canonical) => Util.Url.makeAbsoluteUrl(canonical)
  }

  let description = description->MetaDescription.shortenForSocialPreview

  let title = switch title {
  | None
  | Some("") => siteName
  | Some(title) => title
  }

  let ogTitle = switch ogTitle {
  | Some(ogTitle) => ogTitle
  | None => title
  }

  let ogImage = switch ogImage {
  | None
  | Some("") =>
    let suffix = ogIllustration->Option.isSome ? "&illustrated=4" : ""
    Util.Url.makeOpenGraphImageUrl(pageUrl) ++ suffix
  | Some(ogImage) => ogImage
  }

  let ogDescription = switch ogDescription {
  | None => description
  | Some(description) => description
  }

  <>
    <title key="title">{React.string(title)}</title>
    <meta charSet="utf-8" />
    <meta
      name="viewport"
      content="width=device-width, initial-scale=1, minimum-scale=1, maximum-scale=1, minimal-ui"
    />
    <meta key="description" name="description" content=description />
    <meta key="keywords" name="keywords" content={Array.join(keywords, ",")} />
    {switch canonical {
    | Some(href) => <link key="canonical" href rel="canonical" />
    | None => React.null
    }}
    <link rel="apple-touch-icon" sizes="180x180" href="/favicon/apple-touch-icon.avif" />
    <link rel="icon" type_="image/avif" sizes="32x32" href="/favicon/favicon-32x32.avif" />
    <link rel="icon" type_="image/avif" sizes="16x16" href="/favicon/favicon-16x16.avif" />
    <link rel="manifest" href="/favicon/site.webmanifest" />

    {/* OG link preview meta data */}
    <meta key="og:site_name" property="og:site_name" content=ogSiteName />
    <meta key="og:locale" property="og:locale" content=ogLocale />
    <meta key="og:title" property="og:title" content=ogTitle />
    <meta key="og:description" property="og:description" content=ogDescription />
    <meta key="og:image" property="og:image" content=ogImage />
    {switch ogIllustration {
    | Some(path) =>
      <meta key="rescript-og-illustration" name="rescript-og-illustration" content=path />
    | None => React.null
    }}

    {/* Twitter Meta */}
    <meta key="twitter:title" name="twitter:title" content=ogTitle />
    <meta key="twitter:description" name="twitter:description" content=ogDescription />
    <meta key="twitter:site" name="twitter:site" content="@rescriptlang" />
    <meta key="twitter:image" name="twitter:image" content=ogImage />
    <meta key="twitter:creator" name="twitter:creator" content="@ReScriptAssoc" />
    <meta key="twitter:card" name="twitter:card" content="summary_large_image" />
    <link rel="alternate" type_="application/rss+xml" title="ReScript Blog" href="/blog/feed.xml" />
    <meta name="docsearch:language" content="en" />
    <meta name="docsearch:version" content={Constants.docSearchVersionTokens->Array.join(",")} />
    {/* Robots meta tag */}
    <meta name="robots" content="index, follow" />
  </>
}
