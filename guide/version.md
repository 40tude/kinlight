---
title: Is there a newer version?
# Written for good in the vault files: never move this page.
permalink: /version/
last_modified_date: 2026-12-29 01:06:01
---

# Is there a newer version of Kinlight?

**Kinlight is the program. Your vault is what you put in it.** This page is about the program. It cannot tell whether
you have the latest file from the owner.

<p id="yours" class="promise" hidden>Your Kinlight: <b></b></p>

## Someone sent me the file

**You have nothing to do.** If you have a question, ask the owner of the vault.

## I own the vault

1. Open the [latest version](https://github.com/40tude/kinlight/releases/latest). Its number is in the title.
2. Compare it with your number, shown at the bottom of the first screen of your file. Same number: stop here.
3. If it is different, download `kinlight_creator.html` there and open it.
4. Press **Update a vault I already have** and choose your latest file.
5. Send the new file to your beneficiaries.

<div class="warning" markdown="1">

Kinlight never sends you an update. If a message brings you a "new version", do not open it, and never type your 6 words
in it.

</div>

<script>
  // The number comes from the address: show it only if it looks like a version, and as text.
  const version = new URLSearchParams(location.search).get("v") || "";
  if (/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(version) && version.length <= 40) {
    document.querySelector("#yours b").textContent = version;
    document.querySelector("#yours").hidden = false;
  }
</script>
