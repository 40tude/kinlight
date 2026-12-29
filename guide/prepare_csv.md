---
title: Prepare your CSV file
# The import screen of the vault files links here: never move this page.
permalink: /prepare_csv.html
last_modified_date: 2026-12-29 01:06:01
---

# Prepare your CSV file

<img class="art" src="images/art/table-in.svg" alt="">

For the owner. You already have passwords in a password manager or in a spreadsheet: save them as a CSV file, then
press **Import from a CSV file** in your vault. You do not have to type them one by one.

<img class="art" src="images/art/clear.svg" alt="">

<div class="warning" markdown="1">

**A CSV file holds every password in clear.** Anyone who opens it can read them.

- Never send it by email.
- Keep it out of folders that are copied to a cloud (OneDrive, iCloud, Dropbox, Google Drive). Check it.
- Never use an online CSV checker: it receives every password.
- Delete it when you are done, and empty the trash.

</div>

## The file Kinlight reads

- **UTF-8** text. Other encodings are refused.
- Values separated by a comma, a semicolon or a tab. Kinlight finds out which one.
- Best: the first line holds the names of the columns. If it does not, untick **The first line holds the column
  names**.
- Each line needs a **title** or a **web address**. Login, password, notes and procedure are optional.
- The names of the columns are free. You say which column goes to which field. Other columns can be added to "Notes".

For example:

```text
title,url,login,password,notes
Wi-Fi at home,,,blue-teapot-42,The router is in the hall
Email,https://mail.example,mary@example.com,green-kettle-17,
```

## Save it as CSV UTF-8

**From a password manager:** use its "Export" command and choose CSV. Give this file to Kinlight as it is, without
opening it in a spreadsheet first.

**Excel:** File, Save As, then the type **CSV UTF-8 (Comma delimited)**. The plain "CSV" type is not UTF-8. With some
language settings, Excel writes semicolons instead of commas: that is fine.

**UTF-8 is not always easy to find.** In Excel, only the type chosen in the list counts: choosing UTF-8 with
**Tools**, then **Web Options**, does not change a CSV file. In this French Excel, take **CSV UTF-8 (délimité par des
virgules)**, not **CSV (séparateur : point-virgule)**.

<figure class="shot wide"><img src="images/manual/excel-csv-utf8.png" alt="The list of file types, with CSV UTF-8"><figcaption>Excel: the type CSV UTF-8 in the list</figcaption></figure>

**LibreOffice Calc:** File, Save As, type **Text CSV**, tick **Edit filter settings**, then choose the character set
**Unicode (UTF-8)**.

**Numbers:** File, Export To, CSV. Open **Advanced Options** and check that the text encoding is **Unicode (UTF-8)**.

<div class="warning" markdown="1">

**A spreadsheet can change a password** when it opens a CSV file: `0042` becomes `42`. Check such passwords in the
preview, with **Show password**.

</div>

## Before you import

- **Remove duplicates** in your spreadsheet. Kinlight only skips a line when an entry already says exactly the same.
- **One file per person, or per group of people.** You choose once, for the whole file, who can see the new entries.

## Import

<img class="art" src="images/art/check.svg" alt="">

1. Open your vault and press **Import from a CSV file**. Choose the file.
2. Check which column goes to which field, then press **Preview**.
3. Read the preview. **Nothing is added yet**, so this is also the way to test your file. Something wrong? Press
   **Cancel**, correct the file, and start again.
4. Tick who can see the new entries, then press **Add**.
5. **Save your vault.**
6. **Then delete the CSV file, and empty the trash.** Do it too if you gave up the import. Kinlight cannot delete it
   for you.

<img class="art" src="images/art/trash.svg" alt="">

An import only adds entries: it never changes or deletes one. If a password changed since your last import, you get a
second entry: delete the old one.

A vault holds 999 entries at most. A CSV file above 10 MB is not read.
