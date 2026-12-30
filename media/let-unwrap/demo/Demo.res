type user = {name: string}

@module("./users.mjs")
external fetchUser: string => promise<result<string, string>> = "fetchUser"
@module("./users.mjs")
external decodeUser: string => result<user, string> = "decodeUser"
@module("./users.mjs")
external ensureUserActive: user => promise<result<unit, string>> = "ensureUserActive"

let getUser = async id => {
  let? Ok(raw) = await fetchUser(id)
  let? Ok(user) = decodeUser(raw)
  let? Ok() = await ensureUserActive(user)
  Ok(user)
}

type contact = {emails: array<string>}

let getEmail = (contacts, i) => {
  let? Some(contact) = contacts[i]
  let? Some(email) = contact.emails[0]
  Some(email->String.toLowerCase)
}
