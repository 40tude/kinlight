---
title: Questions and answers
---

# Questions and answers

<img class="art" src="images/art/questions.svg" alt="">

<div class="choices">
<a href="#owner"><b>Owner</b>I own a vault</a>
<a href="#beneficiary"><b>Beneficiary</b>Someone sent me a file</a>
</div>

## Owner

<details markdown="1">
<summary>There are no categories. How do I sort my entries?</summary>

Kinlight has no categories, by design: no list of categories suits everybody. Your titles make your own.

Start each title with the same word: first the family, then the name.

- Bank - Main account
- Bank - Savings
- Health - Insurance

Entries are sorted by title, so a family stays together.

To let a person see a whole family, edit this person, type "Bank" in "Search a title", then press "Tick all". The button
ticks only the entries found.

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

## Beneficiary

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
<summary>Something does not work. Whom can I tell?</summary>

Write to kinlight.help@gmail.com, or [open an issue on GitHub](https://github.com/40tude/kinlight/issues). An issue is public and needs a GitHub account.

Say what you were doing, what you saw, your device, and the version shown under the first screen.

**Never send your vault or your 6 words.** Check your screenshots before sending them.

</details>

## iPhone and iPad

<details markdown="1">
<summary>Can I open a vault on an iPhone or iPad?</summary>

<a id="iphone"></a>

On an iPhone or iPad, tapping the file only shows a preview, and Kinlight does not work there.

If you have nothing else, there is a detour with **Shortcuts**, an app made by Apple. Use it to **read** a vault. Saving changes this way has not been tested. The names below may differ with your version of iOS.

First, keep the file: tap it, then **Share**, then **Save to Files**.

Then, once only, create a new shortcut in **Shortcuts** with these 4 actions, in this order:

1. **Select File**, then pick the file you just saved.
2. **Base64 Encode**. Set **Line Breaks** to **None**.
3. **Text**. Type `data:text/html;base64,` then add the variable **Base64 Encoded** right after it, with no space.
4. **Open URLs**, with this text.

To read your vault, run the shortcut and choose the file. It opens in Safari.

</details>
