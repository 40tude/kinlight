# Kinlight V(-1) : test go / no-go avec StatiCrypt

But : vérifier qu'un **seul fichier HTML chiffré** (données dans la page, ouverture avec une phrase de passe dans n'importe quel navigateur) est utilisable par une personne sans compétence technique.

> ⚠️ **JAMAIS de vrais secrets pendant ce test.** Le fichier source est en clair et ce dossier est synchronisé par OneDrive. On n'utilise que les faux mots de passe de `source/coffre_test.html`.

Outil : [StatiCrypt](https://github.com/robinmoisson/staticrypt) v3.5.4 (open source, AES-256 + PBKDF2-SHA256 600 000 itérations, via WebCrypto du navigateur).

---

## 1. Prérequis (PC, PowerShell 7)

- [ ] Node.jsv installé : `node -v` (≥ 18). Sinon : `winget install OpenJS.NodeJS.LTS`, puis rouvrir PowerShell.
- [ ] Se placer dans le dossier :
  ```powershell
  Set-Location "$env:USERPROFILE\OneDrive\Documents\Programmation\rust\30_kinlight\v_minus1"
  ```
- [ ] StatiCrypt répond : `npx staticrypt@3.5.4 --version` (accepter le téléchargement si demandé).

## 2. Fichier source (déjà prêt)

- [ ] Ouvrir `source/coffre_test.html` dans le navigateur : 2 fiches (Microsoft, Banque) avec **faux** mots de passe + 1 procédure courte.
- [ ] (Optionnel) Le modifier à la main. C'est du HTML simple ; StatiCrypt ne lit pas le Markdown.

## 3. Choisir la phrase de passe de test

- [ ] Choisir une phrase de **5 ou 6 mots** au hasard, en minuscules, séparés par des tirets (ex. de forme : `moulin-girafe-orage-violon-tasse`). Ne pas réutiliser une vraie phrase.
- [ ] L'écrire sur papier. Elles servira au moment de l'encodatge ainsi qu'au bêta-testeur.

## 4. Chiffrer

```powershell
npx staticrypt@3.5.4 source/coffre_test.html -d encrypted `
  --remember false --config false `
  --template-title "Coffre de Philippe" `
  --template-instructions "Tapez la phrase de passe que Philippe vous a donnée." `
  --template-placeholder "Phrase de passe" `
  --template-button "Ouvrir" `
  --template-error "Phrase de passe incorrecte, réessayez."
```

- [ ] Sans `-p`, StatiCrypt **demande** la phrase de passe (elle ne reste pas dans l'historique PowerShell). La taper.
- [ ] Vérifier que `encrypted/coffre_test.html` existe.
- [ ] `--remember false` : pas de case « Se souvenir de moi ». `--config false` : pas de fichier `.staticrypt.json`.
- [ ] Ouvrir `encrypted/coffre_test.html` avec le Bloc-notes : on ne doit voir **aucun** faux mot de passe en clair (chercher `Faux-` avec Ctrl+F).

## 5. Tests sur PC

- [ ] **Hors ligne** : couper le Wi-Fi, double-cliquer sur `encrypted/coffre_test.html`, taper la phrase → le coffre s'affiche.
- [ ] **Mauvaise phrase** : message d'erreur clair, rien ne s'affiche.
- [ ] **Autre navigateur** (Edge si Chrome, ou Firefox) : ouverture OK.
- [ ] Fermer puis rouvrir l'onglet : la phrase est **redemandée**.
- [ ] Copier le fichier sur une **clé USB**, l'ouvrir depuis la clé : OK.

## 6. Tests sur téléphone

> Point à surveiller : StatiCrypt v3 utilise WebCrypto, qui exige un contexte « sécurisé » (https, localhost ou fichier local). Sur mobile, un fichier ouvert depuis une pièce jointe ou une appli Fichiers peut ne pas déchiffrer. C'est exactement ce qu'on teste.

- [ ] S'envoyer le fichier chiffré par **e-mail** en pièce jointe. L'ouvrir sur le téléphone depuis l'appli mail.
- [ ] Même chose via **OneDrive / Google Drive** (télécharger, puis ouvrir depuis Fichiers).
- [ ] Noter, pour chaque voie : s'ouvre ? phrase acceptée ? lisible sans zoomer ?

| Voie | Navigateur / appli | S'ouvre ? | Déchiffre ? | Lisible ? |
|---|---|---|---|---|
| PC Chrome hors ligne | | | | |
| PC autre navigateur | | | | |
| Clé USB | | | | |
| Téléphone, pièce jointe mail | | | | |
| Téléphone, cloud | | | | |

## 7. Bêta-testeur (zéro compétence technique)

- [ ] Envoyer le fichier chiffré par **e-mail**, avec un message court, sans explication technique : « Ouvre la pièce jointe, je te donne le mot de passe par téléphone. »
- [ ] Donner la phrase de passe par **un autre canal** (oral, SMS), jamais dans le même e-mail.
- [ ] **Observer sans aider** (en vrai ou au téléphone). Ne répondre qu'en cas de blocage total, et noter où.
- [ ] Lui demander de lire le mot de passe de la Banque Exemple → doit trouver `Faux-Nuage-Train-77`.
- [ ] Noter : appareil utilisé, temps total, nombre de blocages, ses mots exacts (« je ne sais pas quoi faire avec ce fichier »…).

## 8. Décision go / no-go

| Critère | Seuil GO | Résultat |
|---|---|---|
| Le bêta-testeur ouvre seul (zéro aide) | Oui | |
| Temps pour lire le mot de passe banque | < 5 min | |
| Ouverture sur téléphone (au moins une voie simple) | Oui | |
| Ouverture hors ligne sur PC | Oui | |
| Mauvaise phrase → message compréhensible | Oui | |
| Aucun secret en clair dans le fichier chiffré | Oui | |
| Ressenti de Philippe : « je ferais confiance à ça » | Oui | |

- [ ] **GO** : le format « fichier HTML chiffré unique » est validé → on construit Kinlight dessus (Argon2id, une phrase par bénéficiaire, etc.).
- [ ] **NO-GO** : noter le point bloquant principal → on décide : corriger (ex. hébergement https pour le mobile) ou arrêter.

## 9. Ménage

- [ ] Supprimer les copies de test (e-mails envoyés, fichiers sur le téléphone du bêta-testeur, clé USB).
- [ ] Me renvoyer le tableau du §6 et la grille du §8 remplis dans le chat.
