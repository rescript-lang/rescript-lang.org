open Cypress

describe("Blog code tabs", () => {
  it("shows ReScript and generated JavaScript with links to the full examples", () => {
    visit("/blog/let-unwrap/")
    let examples = ["getUser", "getUser", "getEmail", "withFriendlyError"]
    examples->Array.forEachWithIndex(
      (name, index) => {
        let tab = `.md-codetab:eq(${index->Int.toString})`
        get(tab)->containsChild("ReScript")->should("be.visible")->ignore
        get(tab ++ " a[href*='/try?']")
        ->attribute("href")
        ->shouldInclude("version=13.0.0-alpha.7")
        ->shouldInclude("experiments=LetUnwrap")
        ->ignore
        get(tab)->containsChild("JS Output")->click->ignore
        get(tab ++ " pre")->shouldContainText("function " ++ name)->ignore
        get(tab)->containsChild("ReScript")->click->ignore
        get(tab ++ " pre")->shouldContainText("let " ++ name)->ignore
      },
    )
  })
})
