open Cypress

describe("Blog Playground examples", () => {
  it("compiles edited ReScript with the v13 compiler and reports genuine errors", () => {
    visit("/blog/let-unwrap/")
    let example = "[data-testid='playground-example']:first"
    get(example ++ " a")->shouldContainText("Open in Playground")->ignore
    get(example ++ " button")->containsChild("Edit example")->click->ignore
    get(example ++ " button")->containsChild("Compile")->click->ignore
    get(example ++ " [aria-live]")->shouldContainText("Compiled successfully.")->ignore
    get(example)->shouldContainText("async function getUser")->ignore

    get(example ++ " textarea")
    ->typeWithOptions("{selectall}{backspace}let n: int = \"wrong\"", {"force": false, "delay": 0})
    ->ignore
    get(example ++ " button")->containsChild("Compile")->click->ignore
    get(example ++ " [aria-live]")->shouldContainText("Compilation failed.")->ignore
    get(example)->shouldContainText("string")->ignore
  })
})
