type social = X(string) | Bluesky(string)

type author = {
  username: string,
  fullname: string,
  role: string,
  imgUrl: string,
  social: social,
}

type badge =
  | Release
  | Testing
  | Preview
  | Roadmap
  | Community

type attributes = {
  author: string,
  co_authors: Nullable.t<array<author>>,
  date: DateStr.t,
  previewImg: Nullable.t<string>,
  articleImg: Nullable.t<string>,
  badge: Nullable.t<string>,
  canonical: Nullable.t<Path.t>,
  category?: string,
  id?: string,
  keywords?: array<string>,
  name?: string,
  description: Nullable.t<string>,
  metaTitle: Nullable.t<string>,
  order?: int,
  path?: string,
  section?: string,
  summary?: string,
  status?: string,
  slug?: string,
  title: string,
}

type t = {
  __raw: string,
  attributes: attributes,
}

type remarkPlugin

type tree

@module("remark-gfm")
external gfm: remarkPlugin = "default"

@module("mdast-util-to-string")
external childrenToString: {..} => string = "toString"

let sortSection = mdxPages =>
  Array.toSorted(mdxPages, (a: attributes, b: attributes) =>
    switch (a.order, b.order) {
    | (Some(orderA), Some(orderB)) =>
      switch Int.compare(orderA, orderB) {
      | 0. => String.compare(a.title, b.title)
      | result => result
      }
    | (Some(_), None) => -1.0
    | (None, Some(_)) => 1.0
    | (None, None) => String.compare(a.title, b.title)
    }
  )

let groupBySection = mdxPages =>
  Array.reduce(mdxPages, Dict.make() :> Dict.t<array<attributes>>, (acc, item) => {
    let section = item.section->Option.flatMap(Dict.get(acc, _))
    switch section {
    // If the section already exists, add this item to it
    | Some(section) => section->Array.push(item)
    // otherwise create a new section with this item
    | None => item.section->Option.forEach(section => acc->Dict.set(section, [item]))
    }
    acc
  })

let filterMdxPages = (mdxPages, path) =>
  Array.filter(mdxPages, mdx => mdx.path->Option.map(String.includes(_, path))->Option.getOr(false))

@module("unist-util-visit") external visit: (tree, string, {..} => unit) => unit = "visit"

let remarkReScriptPrelude = tree => {
  let prelude = ref("")

  visit(tree, "code", node =>
    if node["lang"] === "res prelude" {
      prelude := prelude.contents + "\n" + node["value"]
    }
  )

  if prelude.contents->String.trim !== "" {
    visit(tree, "code", node => {
      if node["lang"] === "res" {
        let metaString = switch node["meta"]->Nullable.make {
        | Value(value) => value
        | _ => ""
        }

        node["meta"] =
          metaString +
          JSON.stringifyAny(prelude.contents)->Option.mapOr("", prelude => " prelude=" + prelude)

        Console.log2("⇢ Added meta to code block:", node["meta"])
      }
    })
  }
}

let remarkLinkPlugin = (tree, vfile) => {
  visit(tree, "link", node => {
    let url = node["url"]

    // The dev server behaves differently than production builds, so we need to not fail here
    let filePath = switch (vfile["history"][0], Env.dev) {
    | (Some(path), _) => path
    | (None, false) =>
      JsExn.throw(
        `File path not found for vfile: ${JSON.stringifyAny(vfile)->Option.getOr("unknown vfile")}`,
      )
    | (None, true) => ""
    }

    // Direct links to the homepage are OK
    if url == "https://rescript-lang.org" {
      ()
      // Relative paths should be used as much as possible
    } else if url->String.includes("https://rescript-lang.org") {
      JsExn.throw(
        Error(
          `Links to rescript-lang.org are not allowed in MDX files, you should use a relative link instead: ${url} in file ${filePath}`,
        ),
      )
    } else if url->String.startsWith("http") || url->String.startsWith("#") {
      ()
    } else if (
      (!(url->String.includes("api")) && url->String.startsWith("/docs/")) ||
      url->String.startsWith("/blog/") ||
      url->String.startsWith("/community/") ||
      url->String.startsWith("/syntax-lookup/")
    ) {
      JsExn.throw(
        Error(`Link to mdx file should use the relative path: ${url} in file ${filePath}`),
      )
    } else if url->String.startsWith(".") {
      let (path, hash) = {
        let splitHref = url->String.split("#")
        (
          splitHref[0]->Option.getOr("/"),
          splitHref[1]->Option.map(hash => "#" ++ hash)->Option.getOr(""),
        )
      }

      let filePath =
        filePath
        ->String.split("/")
        ->Array.filter(part => !(part->String.includes(".mdx")) || !(part->String.includes(".md")))
        ->Array.join("/")

      // Strip put any file extensions from internal links
      node["url"] =
        Node.Path.resolve(filePath, path)
        ->String.replace(vfile["cwd"] ++ "/markdown-pages", "")
        ->String.replaceAll(".mdx", "")
        ->String.replaceAll(".md", "") ++ hash
    } else if url->String.startsWith("/") {
      ()
    } else {
      JsExn.throw(Error(`Unrecognized link format in MDX: ${url} in file ${filePath}`))
    }
  })
}

external makePlugin: 'a => remarkPlugin = "%identity"

let remarkReScriptPreludePlugin = makePlugin(_options =>
  (tree, _vfile) => remarkReScriptPrelude(tree)
)

let remarkLinkPlugin = makePlugin(_options => (tree, vfile) => remarkLinkPlugin(tree, vfile))

// converts the inner text of headings to kebab-case IDs
let anchorLinkPlugin = (tree, _vfile) => {
  let headingIds = Url.makeAnchorIdState()

  visit(tree, "heading", node => {
    let planText = childrenToString(node)
    let id = Url.makeUniqueAnchorId(~state=headingIds, ~title=planText)
    node["data"] = {
      "hProperties": {
        "id": id,
        "title": planText,
      },
    }
  })
}

let anchorLinkPlugin = makePlugin(_options => (tree, vfile) => anchorLinkPlugin(tree, vfile))

// Turn only explicitly marked fences into interactive examples. Keeping the
// source in normal fences also lets the documentation tooling extract it.
let playgroundExamplesPlugin = makePlugin(_options =>
  (tree, _vfile) => {
    let prelude = ref([])
    visit(tree, "code", node =>
      if node["lang"] === "res" && node["meta"] === "prelude" {
        prelude.contents->Array.push(node["value"])
      }
    )
    visit(tree, "code", node => {
      let meta = node["meta"]
      if node["lang"] === "res" && (meta === "playground" || meta === "playground with-prelude") {
        let sourcePrelude =
          meta === "playground with-prelude" ? prelude.contents->Array.join("\n") : ""
        let attributes = [
          {"type": "mdxJsxAttribute", "name": "code", "value": node["value"]},
          {
            "type": "mdxJsxAttribute",
            "name": "prelude",
            "value": sourcePrelude,
          },
        ]
        node["type"] = "mdxJsxFlowElement"
        node["name"] = "PlaygroundExample"
        node["attributes"] = attributes
        node["children"] = []
      }
    })
  }
)

let plugins = [
  remarkLinkPlugin,
  gfm,
  playgroundExamplesPlugin,
  remarkReScriptPreludePlugin,
  anchorLinkPlugin,
]
