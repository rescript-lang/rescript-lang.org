export const steps = [];
export async function fetchUser(id) {
  steps.push("fetch");
  return id === "missing" ? {TAG: "Error", _0: "Not found"} : {TAG: "Ok", _0: id};
}
export function decodeUser(raw) {
  steps.push("decode");
  return raw === "bad" ? {TAG: "Error", _0: "Decode error"} : {TAG: "Ok", _0: {name: raw}};
}
export async function ensureUserActive() {
  steps.push("active");
  return {TAG: "Ok", _0: undefined};
}
