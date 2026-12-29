@module("../../styles/playground.css?url")
external playgroundCss: string = "default"

type stylesheet = {rel: string, href: string}

let links = () => [{rel: "stylesheet", href: playgroundCss}]

type props = {
  bundleBaseUrl: string,
  versions: array<string>,
}

@val external deployedVersions: array<string> = "__PLAYGROUND_VERSIONS__"

let loader = async () => {
  try {
    switch (Node.Process.Env.playgroundBundleEndpoint, Node.Process.Env.nodeEnv) {
    | (Some(_), _) | (None, "development") =>
      let baseUrl =
        Node.Process.Env.playgroundBundleEndpoint->Option.getOr("https://cdn.rescript-lang.org")
      let response = await WebAPI.Fetch.fetch(baseUrl ++ "/playground-bundles/versions.json")
      if !response.ok {
        panic("Could not load compiler versions")
      }
      let json = await WebAPI.Response.json(response)
      let versions =
        json
        ->JSON.Decode.array
        ->Option.getOrThrow
        ->Array.map(json => json->JSON.Decode.string->Option.getOrThrow)
      Some({bundleBaseUrl: baseUrl, versions})
    | (None, _) =>
      // Only offer the versions that were synced into this exact deployment.
      Some({bundleBaseUrl: "/playground-bundles", versions: deployedVersions})
    }
  } catch {
  | JsExn(e) =>
    Console.error2("error while fetching compiler versions", e)
    None
  }
}

module ClientOnly = {
  @react.component
  let make = (~bundleBaseUrl, ~versions) => {
    <React.Suspense fallback={<div className="h-full bg-gray-100  min-h-screen" />}>
      <PlaygroundLazy bundleBaseUrl versions />
    </React.Suspense>
  }
}

let default = () => {
  let data = ReactRouter.useLoaderData()
  <>
    <Meta
      title="ReScript Playground" description="Try ReScript in the browser" ogImage="/og/try.avif"
    />

    {switch data {
    | Some({bundleBaseUrl, versions}) => <ClientOnly bundleBaseUrl versions />
    | None =>
      <div className="mt-16 p-5 text-xl text-red-500 self-center">
        <h1>{React.string("Oops an error occurred!")}</h1>
        {React.string("The playground cannot be loaded, please try again in a few moments.")}
      </div>
    }}
  </>
}
