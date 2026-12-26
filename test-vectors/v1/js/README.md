# kinlight-v1 decoder in JavaScript

Opens a Kinlight vault without any Kinlight code. It was written from
[`docs/FORMAT-v1.md`](../../../docs/FORMAT-v1.md) only and uses nothing but the modules built into
Node.js. This folder is self-contained: you can copy it elsewhere and run it.

You need [Node.js](https://nodejs.org) 24.7 or later.

Run these commands from this folder.

Check the sample vault (fake data):

```powershell
node decode.mjs
```

Open a vault, HTML file or JSON block:

```powershell
node decode.mjs C:\path\to\vault.html
```

The passphrase is asked on the terminal and **is shown while you type**. Everything that this
passphrase gives access to is then printed, passwords included.

| File | Content |
|---|---|
| `decode.mjs` | The decoder |
| `family.vault.json` | Sample vault |
| `family.expected.json` | Its passphrases and what each person must see |
| `bip39_english.txt` | Word list of the format, for the control words |

The three data files are written by the generator of Kinlight: do not edit them.
