open RescriptCompilerApi

type state = Idle | Busy | Checked(CompilationResult.t) | Unavailable

let version = {Semver.major: 13, minor: 0, patch: 0, preRelease: Some(Alpha(7))}
let versionLabel = version->Semver.toString

let formatErrors = (error: CompileFail.t) =>
  switch error {
  | SyntaxErr(errors) | TypecheckErr(errors) | OtherErr(errors) =>
    errors->Array.map(LocMsg.toCompactErrorLine(~prefix=#E, _))->Array.join("\n")
  | WarningErr(warnings) => warnings->Array.map(Warning.toCompactErrorLine)->Array.join("\n")
  | WarningFlagErr(warning) => warning.msg
  }

@react.component
let make = (~code: string, ~prelude="") => {
  let (value, setValue) = React.useState(() => code)
  let (editing, setEditing) = React.useState(() => false)
  let (state, setState) = React.useState(() => Idle)
  let source = prelude === "" ? value : prelude ++ "\n\n" ++ value
  let playgroundUrl =
    "/try?version=" ++
    versionLabel ++
    "&module=esmodule&experiments=LetUnwrap&code=" ++
    source->LzString.lzString.compressToEncodedURIComponent

  let compile = async () => {
    setState(_ => Busy)
    try {
      switch await CompilerManagerHook.compileExample(~version, source) {
      | Ok(result) => setState(_ => Checked(result))
      | Error(_) => setState(_ => Unavailable)
      }
    } catch {
    | _ => setState(_ => Unavailable)
    }
  }

  let buttonClass = "rounded border border-gray-20 px-3 py-1 text-14 font-semibold hover:bg-gray-20"
  let status = switch state {
  | Idle => ""
  | Busy => "Compiling…"
  | Checked(Success({warnings: []})) => "Compiled successfully."
  | Checked(Success(_)) => "Compiled with warnings."
  | Checked(_) => "Compilation failed."
  | Unavailable => "Couldn’t load the compiler. Try again or open the full Playground."
  }

  <div className="my-5 min-w-0" dataTestId="playground-example">
    {if editing {
      <textarea
        ariaLabel="ReScript example"
        spellCheck=false
        className="block w-full rounded border border-gray-20 bg-gray-10 p-4 font-mono text-14 text-gray-80"
        rows={min(18, value->String.split("\n")->Array.length + 1)}
        value
        disabled={state === Busy}
        onChange={event => {
          let next = ReactEvent.Form.target(event)["value"]
          setValue(_ => next)
          setState(_ => Idle)
        }}
      />
    } else {
      <CodeExample code lang="rescript" showCopyButton=true />
    }}
    <div className="mt-2 flex flex-wrap items-center gap-2">
      {if !editing {
        <button type_="button" className=buttonClass onClick={_ => setEditing(_ => true)}>
          {React.string("Edit example")}
        </button>
      } else {
        <button
          type_="button"
          className=buttonClass
          disabled={state === Busy}
          onClick={_ => {
            compile()->ignore
          }}
        >
          {React.string("Compile")}
        </button>
      }}
      <a
        className="px-2 text-14 underline"
        href=playgroundUrl
        target="_blank"
        rel="noopener noreferrer"
      >
        {React.string("Open in Playground")}
      </a>
    </div>
    <div ariaLive=#polite className="mt-2 text-14">{React.string(status)}</div>
    {switch state {
    | Checked(Success({jsCode, warnings})) =>
      <>
        {if warnings->Array.length > 0 {
          <pre className="overflow-auto whitespace-pre-wrap text-14">
            {warnings->Array.map(Warning.toCompactErrorLine)->Array.join("\n")->React.string}
          </pre>
        } else {
          React.null
        }}
        <CodeExample code=jsCode lang="javascript" showCopyButton=true />
      </>
    | Checked(Fail(error)) =>
      <pre className="overflow-auto whitespace-pre-wrap text-14">
        {error->formatErrors->React.string}
      </pre>
    | Checked(UnexpectedError(message)) =>
      <pre className="overflow-auto whitespace-pre-wrap text-14">{React.string(message)}</pre>
    | Checked(Unknown(_)) | Idle | Busy | Unavailable => React.null
    }}
  </div>
}
