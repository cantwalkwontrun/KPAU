// Run from the source directory. Keep the DPAPI file outside the source and release.
const crypto = require("node:crypto");
const fs = require("node:fs");
const path = require("node:path");
const { execFileSync } = require("node:child_process");
const [, , operation, secret, directory, notesPath] = process.argv;
const publicPath = "src/release.pub";
function dpapi(data, method) {
  const result = execFileSync(
    path.join(
      process.env.SystemRoot,
      "System32",
      "WindowsPowerShell",
      "v1.0",
      "powershell.exe",
    ),
    [
      "-NoProfile",
      "-NonInteractive",
      "-Command",
      "$ErrorActionPreference='Stop'; Add-Type -AssemblyName System.Security; $a=[Convert]::FromBase64String([Console]::In.ReadToEnd()); [Convert]::ToBase64String([Security.Cryptography.ProtectedData]::" +
        method +
        "($a,$null,'CurrentUser'))",
    ],
    { windowsHide: true, input: data.toString("base64"), encoding: "utf8" },
  );
  return Buffer.from(result.trim(), "base64");
}
if (operation === "init" && secret && !fs.existsSync(publicPath)) {
  const pair = crypto.generateKeyPairSync("ed25519");
  const bytes = pair.privateKey.export({ format: "der", type: "pkcs8" });
  fs.writeFileSync(secret, dpapi(bytes, "Protect"), { flag: "wx" });
  fs.writeFileSync(
    publicPath,
    Buffer.from(pair.publicKey.export({ format: "jwk" }).x, "base64url"),
    { flag: "wx" },
  );
} else if (operation === "sign" && secret && directory) {
  const key = crypto.createPrivateKey({
    key: dpapi(fs.readFileSync(secret), "Unprotect"),
    type: "pkcs8",
    format: "der",
  });
  const pub = crypto.createPublicKey(key);
  if (
    !Buffer.from(pub.export({ format: "jwk" }).x, "base64url").equals(
      fs.readFileSync(publicPath),
    )
  )
    throw Error("Wrong release key");
  const bytes = fs.readFileSync(path.join(directory, "KPAU.exe"));
  const version = fs
    .readFileSync("Cargo.toml", "utf8")
    .match(/^version = "([0-9.]+)"/m)[1];
  const sha256 = crypto.createHash("sha256").update(bytes).digest("hex");
  const message = Buffer.from(
    "KPAU-win64-v1\n" + version + "\n" + sha256 + "\n",
  );
  const signature = crypto.sign(null, message, key).toString("base64");
  if (!crypto.verify(null, message, pub, Buffer.from(signature, "base64")))
    throw Error("Signing failed");
  const manifest = { version, sha256, signature };
  // Keep the original signature for older clients. Bind optional release notes
  // to this exact version and executable with a separate signature.
  if (notesPath) {
    const notes = fs
      .readFileSync(notesPath, "utf8")
      .replace(/\r\n?/g, "\n")
      .trim();
    if (!notes) throw Error("Release notes are empty");
    manifest.notes = notes;
    manifest.notes_signature = crypto
      .sign(
        null,
        Buffer.from(["KPAU-notes-v1", version, sha256, notes].join("\n")),
        key,
      )
      .toString("base64");
  }
  const json = JSON.stringify(manifest, null, 2) + "\n";
  if (Buffer.byteLength(json) > 4096)
    throw Error(
      "Shorten the release notes to keep KPAU.json within 4096 bytes",
    );
  fs.writeFileSync(path.join(directory, "KPAU.json"), json);
} else
  throw Error(
    "Use init <new key path> once, or sign <existing key path> <directory containing KPAU.exe> [notes.txt]",
  );
