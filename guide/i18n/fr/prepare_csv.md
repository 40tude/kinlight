---
title: Préparez votre fichier CSV
last_modified_date: 2026-12-29 10:48:13
translated_from: 2026-12-29 01:06:01
---

# Préparez votre fichier CSV

<img class="art" src="../../images/art/table-in.svg" alt="">

Pour le titulaire. Vous avez déjà des mots de passe dans un gestionnaire de mots de passe ou un tableur : enregistrez-les
dans un fichier CSV, puis appuyez sur **Importer d'un fichier CSV** dans votre coffre. Vous n'avez pas à les taper un par
un.

<img class="art" src="../../images/art/clear.svg" alt="">

<div class="warning" markdown="1">

**Un fichier CSV contient tous les mots de passe en clair.** Toute personne qui l'ouvre peut les lire.

- Ne l'envoyez jamais par courriel.
- Gardez-le hors des dossiers copiés dans un espace en ligne (OneDrive, iCloud, Dropbox, Google Drive). Vérifiez-le.
- N'utilisez jamais un vérificateur de CSV en ligne : il reçoit tous les mots de passe.
- Supprimez-le quand vous avez terminé, et videz la corbeille.

</div>

## Le fichier que Kinlight lit

- Du texte en **UTF-8**. Les autres encodages sont refusés.
- Des valeurs séparées par une virgule, un point-virgule ou une tabulation. Kinlight trouve lequel.
- Le mieux : la première ligne contient les noms des colonnes. Sinon, décochez **La première ligne contient les noms
  des colonnes**.
- Chaque ligne a besoin d'un **titre** ou d'une **adresse web**. Identifiant, mot de passe, notes et procédure sont
  facultatifs.
- Les noms des colonnes sont libres. Vous dites quelle colonne va dans quel champ. Les autres colonnes peuvent être
  ajoutées aux « Notes ».

Par exemple :

```text
titre,adresse,identifiant,mot de passe,notes
Wi-Fi de la maison,,,theiere-bleue-42,La box est dans l'entrée
Courriel,https://mail.example,mary@example.com,bouilloire-verte-17,
```

## Enregistrez-le au format CSV UTF-8

**Depuis un gestionnaire de mots de passe :** utilisez sa commande « Exporter » et choisissez CSV. Donnez ce fichier à
Kinlight tel quel, sans l'ouvrir d'abord dans un tableur.

**Excel :** Fichier, Enregistrer sous, puis le type **CSV UTF-8 (délimité par des virgules)**. Le type **CSV
(séparateur : point-virgule)** n'est pas en UTF-8. Selon les réglages de langue, Excel écrit des points-virgules au lieu
des virgules : cela convient.

**L'UTF-8 n'est pas toujours facile à trouver.** Dans Excel, seul compte le type choisi dans la liste : choisir UTF-8
dans **Outils**, puis **Options Web**, ne change pas un fichier CSV.

<figure class="shot wide"><img src="../../images/manual/excel-csv-utf8.png" alt="La liste des types de fichier, avec CSV UTF-8"><figcaption>Excel : le type CSV UTF-8 dans la liste</figcaption></figure>

**LibreOffice Calc :** Fichier, Enregistrer sous, type **Texte CSV**, cochez **Éditer les paramètres du filtre**, puis
choisissez le jeu de caractères **Unicode (UTF-8)**.

**Numbers :** Fichier, Exporter vers, CSV. Ouvrez les **Options avancées** et vérifiez que l'encodage du texte est
**Unicode (UTF-8)**.

<div class="warning" markdown="1">

**Un tableur peut changer un mot de passe** quand il ouvre un fichier CSV : `0042` devient `42`. Vérifiez ces mots de
passe dans l'aperçu, avec **Afficher le mot de passe**.

</div>

## Avant d'importer

- **Retirez les doublons** dans votre tableur. Kinlight ne saute une ligne que si une fiche dit déjà exactement la même
  chose.
- **Un fichier par personne, ou par groupe de personnes.** Vous choisissez une seule fois, pour tout le fichier, qui
  peut voir les nouvelles fiches.

## Importez

<img class="art" src="../../images/art/check.svg" alt="">

1. Ouvrez votre coffre et appuyez sur **Importer d'un fichier CSV**. Choisissez le fichier.
2. Vérifiez quelle colonne va dans quel champ, puis appuyez sur **Aperçu**.
3. Lisez l'aperçu. **Rien n'est encore ajouté** : c'est donc aussi le moyen d'essayer votre fichier. Quelque chose ne va
   pas ? Appuyez sur **Annuler**, corrigez le fichier, et recommencez.
4. Cochez qui peut voir les nouvelles fiches, puis appuyez sur le bouton **Ajouter**.
5. **Enregistrez votre coffre.**
6. **Supprimez ensuite le fichier CSV, et videz la corbeille.** Faites-le aussi si vous avez renoncé à importer.
   Kinlight ne peut pas le supprimer à votre place.

<img class="art" src="../../images/art/trash.svg" alt="">

Un import ne fait qu'ajouter des fiches : il n'en change ni n'en supprime aucune. Si un mot de passe a changé depuis
votre dernier import, vous obtenez une seconde fiche : supprimez l'ancienne.

Un coffre contient 999 fiches au plus. Un fichier CSV de plus de 10 Mo n'est pas lu.
