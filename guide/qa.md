---
title: Questions and answers
last_modified_date: 2026-12-29 01:06:01
---

# Questions and answers

<img class="art" src="images/art/questions.svg" alt="">

<div class="choices">
<a href="#owner"><b>Owner</b>I own a vault</a>
<a href="#beneficiary"><b>Beneficiary</b>Someone sent me a file</a>
</div>

## Owner

<details markdown="1">
<summary>How do I keep my vault in good shape, and sort my entries?</summary>

See the [good practices for owners](good_practices.html#owner): review your vault, keep your 6 words and a copy of your
file, [sort your entries with their titles](good_practices.html#titles) since there are no categories.

</details>

<details markdown="1">
<summary>I have a JSON file (or another format), not a CSV file. What do I do?</summary>

Kinlight imports one format only: **CSV in UTF-8**. It does not read JSON, Excel files or any other format. See
[Prepare your CSV file](prepare_csv.html).

- **Best: export again, as CSV.** If the file comes from a password manager, go back to it and choose **CSV**. A CSV
  export may leave things out (Bitwarden leaves out cards and identities): add them by hand.
- **No CSV export? Use a spreadsheet on your computer**, then save as **CSV UTF-8**. It works, but it is fiddly. In
  Excel for Windows: **Data**, **Get Data**, **From File**, **From JSON**. In this French Excel: **Données**,
  **Obtenir des données**, **À partir d'un fichier**, **À partir de JSON**.

  <figure class="shot wide"><img src="images/manual/open_json.png" alt="The Excel menu Get Data, From File, with From JSON"><figcaption>Excel: where to find From JSON</figcaption></figure>

  A second window opens, where you turn the list into a table, then expand the columns one by one. LibreOffice Calc
  (free) can also try to open a JSON file. Check the titles and a few passwords before you import.
- **Only a few entries?** Press **Add an entry** and type them.

**Never use an online converter.** Your file holds your passwords in clear. The website may be a phishing trap, made to
collect them.

When you are done, delete the JSON file, the CSV file and any spreadsheet you saved, then empty the trash.

</details>

<details markdown="1">
<summary>How will this file be opened in 20 years?</summary>

<a id="twenty-years"></a>

Most likely as today: in a web browser. Nobody can promise it, so Kinlight does not depend on it. The format of the file
is [published](https://github.com/40tude/kinlight/blob/main/docs/FORMAT-v1.md), and two programs that read it, written
in two languages ([JavaScript](https://github.com/40tude/kinlight/tree/main/test-vectors/v1/js) and
[Rust](https://github.com/40tude/kinlight/tree/main/test-vectors/v1/rust)), are public. A developer can use them, or
write a new one. They still need 6 words.

If you wish, keep a copy of the Kinlight project next to your file:
[this ZIP file from GitHub](https://github.com/40tude/kinlight/archive/refs/heads/main.zip) holds the format and both
programs, and no secret of yours.

**The real question is: will your 6 words still be there in 20 years?** A file can be read again later. Lost words can
never be found, by anybody.

[Keep them on paper](good_practices.html#words), and check that paper each time you
[review your vault, every 6 months](good_practices.html#review).

</details>

<details markdown="1">
<summary>Can I call them at their hotel to compare the control words?</summary>

**NO. Absolutely not.** Call only a number you already had, such as their mobile phone.

In the whole chain, the weakest link is not the encryption. It is the human being.

Example: you receive a message: "It's Bob. My phone is broken, call me at my hotel, here is the number. And here is my
code." You call. You hear the voice of Bob, friendly and in a hurry. It is not Bob: an AI copies their voice. The 4 words
match, because they are the words of the code of the thief. You have just given a stranger everything you chose for Bob.

**The safest way: do it together, in the same room**, and press "We are in the same room". Look away while they write
down their 6 words.

You cannot reach them and cannot meet? Wait. Nothing is lost.

</details>

<details markdown="1">
<summary>Can my family open it only after my death?</summary>

Not by itself. A file that works offline cannot know that you have died, and a date in the file is fooled by changing
the clock of the computer.

You can get close, with a notary. For example, for Bob:

1. Invite Bob as usual. Identify him, add him to the vault and save the file.
2. **Do not send this new file to Bob.** Leave it with your notary, on a USB key.
3. Tell Bob to keep his 6 words, and where the file is.

Until then, Bob has his words, but no file that they open. The notary has the file, but no words.

Know the limits:

- **Any copy saved after you added Bob opens with his words.** If you send a newer file to another person, Bob could get
  it from them.
- After each important change, replace the file at the notary.
- Bob cannot check beforehand that it works.
- If the deposited file is lost and there is no other copy, everything is lost. Leaving it in two places lowers the risk.
- This is no proof of death: it depends on the person who keeps the file.

</details>

## Beneficiary

<details markdown="1">
<summary>I received a vault. What should I do to be ready?</summary>

See the [good practices for beneficiaries](good_practices.html#beneficiary).

</details>

<details markdown="1">
<summary>I lost the file, but I still have my 6 words. What can I do?</summary>

Look for it first: your messages, your downloads, a USB stick. Its name starts with `kinlight_vault_`, then the name of
the owner.

If the owner is alive, ask them to send you their latest file. Your 6 words open it. You do not need a new invitation.

</details>

<details markdown="1">
<summary>I lost the file, and the owner has died. What can I do?</summary>

Your 6 words open any copy that was saved after the owner added you.

- Ask the family and close friends of the owner. Their file is the same as yours: your 6 words open it.
- Look for a USB stick or a printed note among the things of the owner, and ask the notary.
- If you find several files, take the one with the latest date in its name.

Ask for the file only. Never give your 6 words to anybody.

If no copy exists, the content is lost. Nobody can rebuild it, not even Kinlight.

</details>

## A problem

<details markdown="1">
<summary>My vault locked or got hidden by itself. Why?</summary>

After **5 minutes** without a click, a key or a touch in Kinlight, it protects what is on the screen.

- **Nothing to save:** the vault locks. Type your 6 words to open it again.
- **Changes not saved** (owner): the vault is only hidden. Type your 6 words: you find everything as you left it. They
  are not saved yet, so press **Save**.
- **While you were writing down new words:** they are removed. Throw away that paper, new words will be drawn.

Working in another tab or window counts as doing nothing in Kinlight.

</details>

<details markdown="1">
<summary>Something does not work. Whom can I tell?</summary>

Write to kinlight.help@gmail.com, or [open an issue on GitHub](https://github.com/40tude/kinlight/issues). An issue is public and needs a GitHub account.

Say what you were doing, what you saw, your device, and the version shown under the first screen.

**Never send your vault or your 6 words.** Check your screenshots before sending them.

</details>

## iPhone and iPad

<details markdown="1">
<summary>Can I open a vault on an iPhone or iPad?</summary>

<a id="iphone"></a>

On an iPhone or iPad, Apple only shows a preview of the file: nothing in it works.

If you have nothing else, there is a detour with **Shortcuts**, an app made by Apple. Use it to **read** a vault. Saving changes this way has not been tested. The names below may differ with your version of iOS.

First, keep the file: tap it, then **Share**, then **Save to Files**.

Then, once only, create a new shortcut in **Shortcuts** with these 4 actions, in this order:

1. **Select File**, then pick the file you just saved.
2. **Base64 Encode**. Set **Line Breaks** to **None**.
3. **Text**. Type `data:text/html;base64,` then add the variable **Base64 Encoded** right after it, with no space.
4. **Open URLs**, with this text.

To read your vault, run the shortcut and choose the file. It opens in Safari.

</details>
