# Kinlight V0 : maquette multi-vues (un fichier, plusieurs vues)

But : vérifier qu'**un seul fichier HTML chiffré** montre des choses **différentes** selon la phrase de passe tapée : le titulaire voit tout, Pierre voit ses fiches, Paul voit les siennes. Le titulaire peut aussi modifier et réenregistrer.

> ⚠️ **JAMAIS de vrais secrets pendant ce test.** Les phrases de passe ci-dessous sont publiques (écrites dans ce fichier et dans `tools/demo.json`). Ce dossier est synchronisé par OneDrive.

Plus de StatiCrypt : tout est à nous. Argon2id (lib `hash-wasm`, MIT, copiée dans `tools/vendor/`) + AES-256-GCM (WebCrypto du navigateur). Format documenté dans [`FORMAT.md`](FORMAT.md).

---

## Vocabulaire

- **Phrase de passe** : la clé personnelle qui ouvre le coffre (une par personne : titulaire, chaque bénéficiaire). Plusieurs mots, ex. `velo-nuage-tartine-phare-girafe`.
- **Mot de passe** : un secret **rangé dans une fiche** (Microsoft, banque…). Ce n'est jamais ce qu'on tape pour ouvrir le coffre.

## 0. Contenu du dossier

| Fichier | Rôle |
|---|---|
| `coffre_demo.html` | **Le** fichier à tester (déjà généré, faux contenu) |
| `FORMAT.md` | Description du format, pour pouvoir relire le fichier dans 20 ans sans notre code |
| `tools/app.html` | Modèle de la page (interface + déchiffrement) |
| `tools/build.mjs` | Générateur : `demo.json` → `coffre_demo.html` |
| `tools/decrypt.mjs` | Décodeur indépendant en ligne de commande (preuve que le format suffit) |
| `tools/demo.json` | Faux titulaire, faux bénéficiaires, fausses fiches |
| `tools/vendor/` | Argon2id (hash-wasm 4.13.0) + sa licence |

### Les 3 phrases de passe de test

| Personne | Phrase de passe | Doit voir |
|---|---|---|
| Titulaire | `cerise-montagne-lampe-orage-violon` | Microsoft + Banque + Ledger (3 fiches) |
| Pierre DURAND | `velo-nuage-tartine-phare-girafe` | Microsoft + Banque (2 fiches) |
| Paul DURAND | `sable-hibou-guitare-neige-moulin` | Microsoft + Ledger (2 fiches) |

## 1. Prérequis (PC, PowerShell 7)

- [ ] Se placer dans le dossier :
  ```powershell
  Set-Location "$env:USERPROFILE\OneDrive\Documents\Programmation\rust\30_kinlight\v0"
  ```
- [ ] Node.js n'est utile **que** pour les §8 et §10 (`node -v` ≥ 18, déjà installé pour V(-1)). Pour ouvrir le coffre, un navigateur suffit.

## 2. Vue de Pierre

- [ ] Couper le Wi-Fi (test hors ligne).
- [ ] Double-cliquer sur `coffre_demo.html`. L'écran ne montre que « Coffre Kinlight » et un champ : **aucun** nom, aucun titre de fiche.
- [ ] Taper la phrase de passe de Pierre → « Bonjour Pierre », **2 fiches** : *Compte Microsoft* et *Banque Exemple (PIERRE SEUL)*.
- [ ] La fiche *Wallet Ledger (PAUL SEUL)* est **absente**.
- [ ] Bouton « Afficher » sur la banque → `Faux-Nuage-Train-77`. Bouton « Copier », puis coller dans le Bloc-notes : OK.
- [ ] Cocher des étapes de procédure : ça marche (mais ce n'est pas enregistré, c'est normal en V0).
- [ ] Cliquer « Verrouiller » → retour à l'écran de phrase de passe.

## 3. Vue de Paul

- [ ] Même fichier, phrase de passe de Paul → « Bonjour Paul », **2 fiches** : *Compte Microsoft* et *Wallet Ledger (PAUL SEUL)*.
- [ ] La fiche *Banque Exemple (PIERRE SEUL)* est **absente**.
- [ ] ✅ **Point clé** : même fichier, deux vues différentes.

## 4. Mauvaise phrase de passe

- [ ] Taper `nimporte-quoi-du-tout` → message rouge « Phrase de passe incorrecte. », **sans aucun indice** sur la forme attendue. Rien ne s'affiche.
- [ ] Taper la phrase de passe de Pierre avec **une faute** (ex. `velo-nuage-tartine-phare-giraf`) → même message.
- [ ] Noter le temps d'attente après « Ouvrir » (attendu : < 1 s sur PC, 1 à 3 s sur téléphone). C'est volontaire : Argon2id ralentit les attaques.

## 5. Vue du titulaire

- [ ] Phrase de passe du titulaire → « Vous êtes le titulaire », **3 fiches**, chacune avec une liste de cases « Visible par » (un bénéficiaire par ligne).
- [ ] Carte **Bénéficiaires (2)** : une ligne par personne, affichée « Prénom NOM » et triée par nom, avec le nombre de fiches qu'elle voit et les boutons « Modifier » / « Supprimer ».
- [ ] Menu « Afficher le coffre comme… » → *Aperçu : Pierre* : seules ses 2 fiches apparaissent. Idem *Aperçu : Paul*. Revenir sur « Moi (titulaire) ».

## 6. Éditer et réenregistrer (titulaire)

- [ ] « Nouvelle fiche » : titre `Netflix TEST`, mot de passe `Faux-Popcorn-11`, une procédure de 2 lignes. Ne rien cocher puis « Valider » → refus « Cochez au moins un bénéficiaire ».
- [ ] Cocher **Pierre** seulement → « Valider ». Le bandeau jaune « Modifications non enregistrées » apparaît.
- [ ] Sur *Compte Microsoft*, **décocher Paul**.
- [ ] Sur *Wallet Ledger*, décocher Paul (plus personne) → message rouge sous la fiche. Cliquer « Enregistrer » → **refusé** (« visible par personne »). Recocher Paul.
- [ ] Carte Bénéficiaires → « Ajouter un bénéficiaire » : nom `Leroy`, prénom `Jacques` (le nom passe en majuscules), avec la phrase de passe `trop court` → refus (phrase de passe trop faible). Puis `pomme-lune-tracteur-violet-bureau` (deux fois) → « Ajouter ». Ne lui cocher aucune fiche. Il apparaît dans la liste « Jacques LEROY · voit 0 fiche(s) ».
- [ ] Essayer d'ajouter `durand` / `pierre` → refus « … existe déjà » (homonyme interdit). Annuler.
- [ ] Ligne **Pierre** → « Modifier » : nouvelle phrase de passe `nouvelle-phrase-de-pierre-bleu` (deux fois) → « Valider ».
- [ ] « Enregistrer (télécharger) » → un fichier `coffre_AAAAMMJJ_HHMMSS.html` arrive dans *Téléchargements*.
- [ ] Ouvrir ce **nouveau** fichier :
  - [ ] Pierre avec son **ancienne** phrase de passe → « Phrase de passe incorrecte. »
  - [ ] Pierre avec `nouvelle-phrase-de-pierre-bleu` → Microsoft + Banque + Netflix TEST (3 fiches).
  - [ ] Paul → **seulement** Ledger (Microsoft a disparu).
  - [ ] Jacques → « Bonjour Jacques », 0 fiche.
  - [ ] Titulaire → 4 fiches, la version affichée a changé.
- [ ] Rouvrir l'**ancien** `coffre_demo.html` en Pierre avec son ancienne phrase de passe : ça marche encore. Même chose en Paul : il voit toujours Microsoft. ⚠️ **Limite connue** : une copie déjà distribuée ne se « révoque » pas. Il faut remplacer les copies.

### 6 bis. Supprimer un bénéficiaire, changer la phrase de passe du titulaire

- [ ] Ouvrir le nouveau fichier en titulaire. Ligne **Paul** → « Supprimer » → confirmer. Paul disparaît de la liste et des cases « Visible par ».
- [ ] « Enregistrer » → **refusé** : les fiches que seul Paul voyait ne sont plus visibles par personne. Les cocher pour Pierre ou Jacques, puis « Enregistrer » → OK.
- [ ] « Changer ma phrase de passe (titulaire) » : `ours-brun-tasse-velours-orage-nord` (deux fois) → « Changer » → « Enregistrer ».
- [ ] Le dernier fichier téléchargé : ancienne phrase de passe du titulaire refusée, nouvelle acceptée. Paul refusé.
- [ ] Nombre de bénéficiaires : **maximum 999** (une seule constante, `MAX_BENEFICIARIES`, facile à changer). Au-delà, le bouton « Ajouter » se désactive. Pas à tester à la main 😉

## 7. Rien en clair dans le fichier

- [ ] Ouvrir `coffre_demo.html` dans le Bloc-notes, Ctrl+F : `ZEBRE`, `KOALA`, `Ledger`, `Pierre`, `Paul`, `DURAND`, `Faux-`, `Banque` → **aucun résultat**.
- [ ] Ou en PowerShell (doit n'afficher **rien**) :
  ```powershell
  Select-String -Path .\coffre_demo.html -Pattern 'ZEBRE','KOALA','Ledger','Pierre','Paul','DURAND','Faux-','Banque' -CaseSensitive
  ```
- [ ] Faire de même sur le fichier téléchargé au §6 (avec aussi `Jacques`, `LEROY`, `Netflix`).
- [ ] Ne pas chercher « titulaire » : le mot fait partie du texte de l'interface.

> Ce qu'un bénéficiaire peut deviner sans les autres phrases de passe : le **nombre** de personnes et de fiches, et leur taille approximative. Rien d'autre.

## 8. Relire sans la page (autonomie dans 20 ans)

- [ ] Décodeur indépendant (écrit à partir de `FORMAT.md`, ne partage pas de code avec la page) :
  ```powershell
  node tools/decrypt.mjs coffre_demo.html
  ```
  Taper la phrase de passe de Paul → liste ses 2 fiches. Phrase de passe du titulaire → 3 fiches.
- [ ] Lire `FORMAT.md` : est-ce compréhensible pour quelqu'un qui reprendrait le projet ?

## 9. Téléphone

> Même point de vigilance qu'en V(-1) : le déchiffrement exige un contexte « sécurisé ». Ça a marché avec StatiCrypt, ça devrait marcher pareil ici. Argon2id utilise 64 Mo de mémoire : à vérifier sur un vieux téléphone.

- [ ] S'envoyer `coffre_demo.html` par e-mail, l'ouvrir depuis l'appli mail → phrase de passe de Pierre.
- [ ] Via OneDrive / Google Drive (télécharger puis ouvrir depuis Fichiers) → phrase de passe de Paul.
- [ ] Sur téléphone, en titulaire : ajouter une fiche puis « Enregistrer » → le fichier est-il téléchargé ? Se rouvre-t-il ? (bonus, pas bloquant)

| Voie | Navigateur / appli | S'ouvre ? | Pierre OK ? | Paul OK ? | Temps d'ouverture | Lisible ? |
|---|---|---|---|---|---|---|
| PC Chrome/Edge hors ligne | | | | | | |
| PC Firefox | | | | | | |
| Clé USB | | | | | | |
| Téléphone, pièce jointe mail | | | | | | |
| Téléphone, cloud | | | | | | |

## 10. (Optionnel) Régénérer la démo

- [ ] Modifier `tools/demo.json` (fausses données uniquement), puis :
  ```powershell
  node tools/build.mjs
  ```
  → réécrit `coffre_demo.html` avec un nouveau sel, de nouvelles clés et une nouvelle version. Aucun `npm install` nécessaire.

## 11. Décision go / no-go

| Critère | Seuil GO | Résultat |
|---|---|---|
| Pierre et Paul voient des fiches **différentes** avec le même fichier | Oui | |
| Le titulaire voit tout et peut prévisualiser chaque vue | Oui | |
| Mauvaise phrase de passe → message compréhensible | Oui | |
| Aucun titre, nom ou secret en clair dans le fichier (§7) | Oui | |
| Édition + enregistrement produit un fichier qui se rouvre | Oui | |
| Ouverture sur téléphone (au moins une voie simple) | Oui | |
| Temps d'ouverture sur téléphone acceptable | < 5 s | |
| Le décodeur indépendant relit le fichier (§8) | Oui | |
| Modifier / supprimer un bénéficiaire et changer sa phrase de passe (§6, §6 bis) | Oui | |
| NOM + Prénom clairs, liste triée, homonyme refusé | Oui | |
| Ressenti de Philippe : « l'invisibilité tient » | Oui | |

- [ ] **GO** : le principe « un fichier, plusieurs vues » est validé → prochaine étape : spec V0 propre (éditeur, réécriture en Rust → WASM si on veut, paramètres crypto définitifs).
- [ ] **NO-GO** : noter le point bloquant principal.

## 12. Ménage

- [ ] Supprimer les copies de test (e-mails, fichiers sur le téléphone, *Téléchargements*).
- [ ] Me renvoyer dans le chat le tableau du §9 et la grille du §11 remplis.
