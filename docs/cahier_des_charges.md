<!-- Seule version du cahier des charges depuis le 2026-12-16. Le projet claude.ai lit ce fichier dans le dépôt. -->

# Cahier des charges — Coffre de transmission numérique

Dec 16, 2026 · @Philippe BAUCOUR

## État au 16 décembre 2026 : un fichier, plusieurs vues

Kinlight tient dans **un seul fichier HTML chiffré et autonome** : les données sont dans la page, qui s'ouvre hors ligne dans n'importe quel navigateur, téléphone compris. Chaque personne l'ouvre avec sa propre phrase de passe (passphrase) et ne voit que les fiches qui lui sont destinées. La maquette V0 a passé la grille go/no-go le 16 décembre 2026.

**Facteur de forme retenu**

- Le fichier EST le coffre. Pas d'hébergement (longévité, coût, abonnement), pas d'application native, pas de papier comme support principal.
- Les copies circulent par e-mail, clé USB, cloud (OneDrive, Google Drive) ou dépôt chez un notaire.
- Aucune dépendance à StatiCrypt ni à un service : code et format maison, bibliothèques standard seulement.
- Les pistes antérieures (GitHub Pages, Git embarqué, import CSV, fiches en fichiers .md, un export par bénéficiaire) sont abandonnées ou reportées au backlog ; chaque section concernée le signale.

**Étapes franchies**

| Étape | Ce qui a été testé | Résultat |
| --- | --- | --- |
| V(-1) | Page chiffrée par StatiCrypt 3.5.4 (AES-256-CBC, PBKDF2), faux contenu, ouverte sur PC et téléphone | GO : la méthode « une page chiffrée autonome » tient |
| V0 multi-vues | Un fichier, un titulaire et deux bénéficiaires (Pierre, Paul) aux vues différentes, édition et réenregistrement | GO sur tous les critères testés |

**Grille go/no-go V0 (16 décembre 2026)**

| Critère | Résultat |
| --- | --- |
| Pierre et Paul voient des fiches différentes avec le même fichier | Oui |
| Le titulaire voit tout et prévisualise chaque vue | Oui |
| Mauvaise phrase de passe : message compréhensible, sans indice | Oui |
| Aucun titre, nom ou secret en clair dans le fichier | Oui |
| Édition et enregistrement produisent un fichier qui se rouvre | Oui |
| Ouverture sur téléphone (pièce jointe e-mail, Chrome mobile) | Oui, moins de 1 s |
| Clé USB sous Linux, fichier synchronisé par OneDrive | Oui |
| Décodeur indépendant tools/decrypt.mjs | Oui (phrase de passe du titulaire, 3 fiches) |
| Firefox, toutes plateformes | Pas testé |

**Contenu de la maquette V0 (dossier v0)**

- Technique : HTML et JavaScript sans framework, WebCrypto (AES-256-GCM) et Argon2id (hash-wasm 4.13.0, WebAssembly incorporé dans la page). Pas encore de Rust.
- Format « kinlight-v0 » documenté dans FORMAT.md, relu par un décodeur indépendant d'une soixantaine de lignes.
- Titulaire : ajoute, modifie et supprime des fiches (titre, URL, identifiant, mot de passe, procédure, notes) ; coche « Visible par » pour chaque fiche ; prévisualise le coffre « comme » chaque bénéficiaire ; enregistre, ce qui télécharge un nouveau fichier kinlight\_vault\_Prénom\_NOM\_AAAAMMJJ\_HHMMSS.html ; change sa propre phrase de passe.
- Bénéficiaires : NOM et Prénom obligatoires, affichés « Prénom NOM », triés par nom, homonymes refusés ; ajout, modification, suppression, changement de phrase de passe ; 999 au plus (constante MAX\_BENEFICIARIES), avertissement au-delà de 10.
- Une fiche visible par personne bloque l'enregistrement.

**Limites connues de la V0**

- Une copie déjà distribuée ne se révoque pas : il faut la remplacer.
- Sans phrase de passe, on peut lire le nombre de personnes et de fiches, et la taille approximative des fiches.
- Les étapes cochées par un bénéficiaire ne sont pas enregistrées.
- Phrase de passe du titulaire perdue = tout est perdu, comme une clé Ledger.
- Pas encore d'écran « créer mon coffre » au premier lancement : la démo est générée par tools/build.mjs.

**Prochaines étapes**

1. V1 en cours (suivi : docs/STATUS.md du dépôt). Fait : cœur Rust (kinlight-core) et décodeur en ligne de commande (kinlight-cli). Suivant : kinlight-wasm.
2. Mesurer l’ouverture dans le navigateur sur un téléphone d’entrée de gamme, avant l’interface web : prérequis, car les paramètres Argon2id sont figés (S-01).
3. Interface web en anglais américain, textes dans un seul fichier (F-44), écrans d'invitation compris.
4. Tester la procédure d'invitation (section 4.10) avec de vraies personnes : un conjoint sans compétence technique, en personne ; une personne âgée à distance, guidée au téléphone. Vérifier au passage la phrase de passe imposée (S-04) et la distinction avec les mots de contrôle (I-09).

Critère de succès : un proche réel ouvre le fichier sans aide et retrouve l'accès à un compte critique en moins de 15 minutes (durée à valider).

## 1. Contexte, objectifs et périmètre

L'outil permet à une personne de préparer, de son vivant, tout ce dont ses proches auront besoin pour reprendre ou fermer sa vie numérique en cas de décès ou d'incapacité : secrets d'accès ET procédures pas à pas.

**Problème.** Transmettre une liste de mots de passe ne suffit pas. Les comptes critiques sont protégés par la double authentification (2FA), la biométrie et le téléphone. Sans procédure écrite, un proche sans compétence technique reste bloqué, même avec les mots de passe.

**Objectifs.**

1. Un bénéficiaire sans aucune compétence technique accède aux comptes critiques et suit les procédures sans aide.
2. Le titulaire saisit ses informations guidé par des modèles par service qui signalent ce qui manque.
3. Le contenu reste lisible seul pendant des décennies, hors ligne, sans serveur ni abonnement.
4. L'outil est générique : n'importe qui peut l'utiliser pour transmettre ses propres comptes et mots de passe, sans limitation.

**Dans le périmètre.** Comptes et abonnements, appareils, secrets hors ligne (ex. phrase de récupération Ledger), contrats et assurances, contacts utiles (notaire, conseiller), emplacement des papiers, volontés numériques et procédures associées. On parle bien de Coffre de Transmission Numérique.

**Hors périmètre (v1).** Applications natives, gestionnaire de mots de passe du quotidien (remplissage automatique), synchronisation avec les navigateurs, valeur juridique d'un testament.

**Utilisateurs visés.** Toute personne qui doit réfléchir et préparer la transmission de sa vie numérique. Les profils types sont décrits en section 3.

## 2. Vocabulaire

Ces sept termes sont validés et s'appliquent partout. Ce cahier des charges reste en français ; l’interface et le code emploient le terme de la colonne « Interface (en-US) » (F-44). Les libellés d’interface cités en français dans ce document sont des exemples : le texte réel vient du fichier de textes, sous une clé (tableau des libellés ci-dessous).

| Terme | Interface (en-US) | Définition | Exemples |
| --- | --- | --- | --- |
| Titulaire | Owner | La personne qui remplit et tient à jour le coffre. Elle seule peut le modifier. | Un parent, un indépendant, un retraité |
| Bénéficiaire | Beneficiary | Une personne choisie par le titulaire pour recevoir le coffre, identifiée par NOM et Prénom. Aucune compétence technique supposée. | Conjoint, enfant, tiers de confiance |
| Coffre | Vault | Le fichier HTML chiffré et autonome qui contient toutes les fiches d'un titulaire, avec un numéro de version. Chaque copie du fichier est le coffre entier. | « kinlight\_vault\_Pierre\_DURAND\_20261216\_150350.html » |
| Fiche | Entry | Un élément du coffre. En V0 : titre, URL, identifiant, mot de passe, procédure et notes, saisis à la main dans l'éditeur. Plus tard, des fiches plus riches (2FA, codes de récupération) et un import CSV. | Compte Microsoft, téléphone Samsung, contrat d'assurance vie, phrase de récupération Ledger |
| Procédure | Procedure | Une checklist en texte, à cocher, rangée dans une fiche, qui décrit les opérations à réaliser sur cet élément. Une procédure qui concerne plusieurs éléments (ex. procédure d'urgence) vit dans une fiche dédiée qui cite les autres. | Renouveler Microsoft 365 pour garder 30 ans de photos ; reconstruire le téléphone |
| Phrase de passe | Passphrase | La clé personnelle qui ouvre le coffre : une par personne (titulaire, chaque bénéficiaire), 6 mots tirés au hasard par la page (S-04). Elle n'est stockée nulle part. Ne jamais l'abréger en « phrase », ni l’appeler « password » en anglais. | BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER |
| Mot de passe | Password | Un secret rangé dans une fiche, qui ouvre un compte. Il ne sert jamais à ouvrir le coffre. | Le mot de passe du compte Microsoft |

Glossaire complémentaire :

- Copie (Copy) : un exemplaire du fichier coffre remis à un bénéficiaire ou à un tiers (e-mail, clé USB, cloud, notaire). Toutes les copies d'une même version sont identiques.
- Vue (View) : ce qu'une personne voit en ouvrant le coffre avec sa phrase de passe. Un seul fichier, autant de vues que de personnes.
- Code d'invitation (Invitation code) : le code que la page calcule à partir de la phrase de passe tirée au hasard pour un futur bénéficiaire, et qu'il envoie au titulaire. Ce n'est pas un secret (techniquement, une clé publique ; ce mot n'apparaît jamais dans l'interface).
- Mots de contrôle (Control words) : 4 mots de la liste anglaise BIP-39, calculés à partir du code d'invitation, lus à voix haute au téléphone pour vérifier que le code n'a pas été remplacé en route. Ils ne sont pas secrets et n’ouvrent rien : à ne jamais confondre avec les 6 mots de la phrase de passe (I-09).
- Modèle (Template, plus tard) : gabarit de fiche par service, qui pose les bonnes questions et signale ce qui manque (ex. Microsoft : « Double authentification », « Codes de récupération », « Abonnement »).

**Libellés d’interface cités dans ce document.** Propositions en anglais américain, à valider avec le mot retenu pour « fiche » (issue 1). La clé est un exemple de nommage ; le fichier de textes fait foi.

| Libellé cité (FR) | Proposition en-US | Clé de texte (exemple) | Où |
| --- | --- | --- | --- |
| « Je suis invité(e) » | I’ve been invited | invite.start | 4.10 |
| « Copier le code » | Copy the code | invite.copy\_code | 4.10 |
| « Visible par » | Visible to | entry.visible\_to | V-02, V-10 |
| « Enregistrer » | Save | vault.save | F-42 |
| « Créer mon coffre » | Create my vault | vault.create | F-43 |
| « Phrase de passe incorrecte. » | Wrong passphrase. | unlock.wrong\_passphrase | S-10 |
| « Voir » + nom de fiche | See + entry name | entry.see\_ref | 3 |
| Rouge / Orange / Vert | Red / Orange / Green | criticality.red, .orange, .green | K-01 |
| Mots de contrôle | Control words | invite.control\_words | 4.10, I-09 |
| Fichier coffre\_AAAAMMJJ\_HHMMSS.html | kinlight\_vault\_Firstname\_LASTNAME\_YYYYMMDD\_HHMMSS.html | sans objet (nom de fichier) | F-42, A-04 |

## 3. Acteurs et cas d'usage

Deux acteurs, un tiers de secours.

- **Titulaire** : Crée, modifie, versionne le coffre ; désigne les bénéficiaires ; enregistre le fichier coffre et en distribue les copies ; ajoute les bénéficiaires par la procédure d'invitation (4.10).
- **Bénéficiaire** : choisi par le titulaire. Reçoit de la page une phrase de passe tirée au hasard, que le titulaire ne connaît jamais. Lecture seule sur le contenu auquel il a droit d'accéder ; coche les étapes des procédures ; prend des notes privées par fiche.
- **Tiers de secours** : notaire ou coffre bancaire, qui conserve une copie du fichier coffre (clé USB) et éventuellement les secrets vitaux sur papier si les bénéficiaires perdent le leur.

**Profils types (personas)**

| Persona | Rôle | Profil | Besoin principal |
| --- | --- | --- | --- |
| Le développeur | Titulaire | \~200 mots de passe dans plusieurs navigateurs, \~10 comptes critiques (Microsoft, Google, GitHub, banques, crypto), 2FA par application, clé Ledger | Ne rien oublier dans les dépendances 2FA et téléphone.  |
| La retraitée | Titulaire | \~30 comptes, carnet papier, banque et impôts en ligne, un smartphone | Être guidée pas à pas ; aucune notion technique |
| Le parent indépendant | Titulaire | Comptes perso et pro mélangés, contrats, assurance vie, abonnements | Procédures claires pour le conjoint et le comptable |
| Le conjoint | Bénéficiaire | Aucune compétence technique, sous le choc du deuil | Savoir par où commencer, ne perdre ni les photos ni l'accès à la banque |
| L'enfant adulte | Bénéficiaire | À l'aise avec un téléphone, vit loin | Ouvrir le coffre à distance, se répartir les tâches |

Publication en ligne : abandonnée. Un titulaire non technique n'a besoin d'aucun compte (GitHub ou autre) : il manipule un seul fichier, qu'il range et envoie comme n'importe quel document. Les pistes GitHub Pages et Git embarqué (isomorphic-git, gitoxide) sont classées au backlog.

**Cas d'usage du titulaire**

1. Créer le coffre : noter la phrase de passe de titulaire tirée au hasard par la page. Perdue, tout est perdu, comme une clé Ledger.
2. Créer des fiches à la main dans l'éditeur (V0). L'import CSV (formats Chrome, Edge, Firefox, Bitwarden, avec choix des colonnes et aperçu) est reporté.
3. Rédiger une procédure dans les fiches qui en ont besoin. Pour renvoyer vers une autre fiche : « Voir » suivi du nom de la fiche, par ex. « Voir Google perso ». Chaque fiche a un identifiant interne caché et un nom lisible unique ; l'outil refuse un nom en double, signale un renvoi introuvable et met à jour les renvois quand une fiche est renommée (hors V0).
4. Consulter le tableau des manques (hors V0) : fiches sans criticité, renvois introuvables, taux de couverture par couleur ; plus tard, biométrie sans code de secours, codes de récupération absents, dépendances circulaires.
5. Ajouter un bénéficiaire, en personne ou par invitation à distance (4.10), et cocher les fiches qu'il voit.
6. Enregistrer : télécharger un nouveau fichier coffre, puis en distribuer les copies (e-mail, clé USB, cloud, notaire). Chaque fichier porte son numéro de version.
7. Recevoir un rappel de mise à jour (hors V0) sur les fiches vitales incomplètes ou sans procédure. ??? Périodicité et canal à décider : rappel calendrier, e-mail, message au lancement.

**Cas d'usage du bénéficiaire**

1. Ouvrir le fichier reçu (double-clic, pièce jointe, cloud) et taper sa phrase de passe.
2. Voir les fiches (et leurs procédures) qui lui sont ouvertes, et seulement celles-là. Plus tard : les fiches vitales en tête de liste.
3. Suivre une procédure, cocher les étapes réalisées, ajouter une note perso, reprendre plus tard là où il s'est arrêté (enregistrement des coches et des notes : hors V0).
4. Vérifier que sa copie est à jour : la version affichée (date) se compare à celle de la dernière copie envoyée par le titulaire.
5. Pour être ajouté : cliquer « Je suis invité(e) » dans le fichier reçu et suivre la procédure d'invitation (4.10).

**Déclenchement de l'accès.** 

- V0: Accès immédiat. Les bénéficiaires sont de confiance et détiennent leur phrase de passe et une copie du fichier dès maintenant. 
- En Vn le titulaire pourra décider accès immédiat, après un délai, après présentation d'un certificat de decès... 
- En Vn+1: Accès différé via une copie et une phrase de passe déposées chez un notaire.

## 4. Exigences fonctionnelles

Le cœur de l'outil, c'est 

- Un coffre
- Une ou plusieurs fiche 
- Chaque fiche comprend (ou pas) une procédure, en texte seul (F-47) : une étape par ligne, chaque étape devient une case à cocher.
- Le bénéficiaire peut insérer ses propres notes, en texte seul (F-47).
- Priorités : **M** = indispensable en v0, **S** = souhaitable, **C** = plus tard.

### 4.1 Types de fiches

En V0, un seul type de fiche, saisi à la main dans l'éditeur : titre, URL, identifiant, mot de passe, procédure (une étape par ligne, chaque étape devient une case à cocher) et notes. L'enjeu de la V0 était le facteur de forme et la gestion multi-bénéficiaires ; il est validé. Les types ci-dessous viendront ensuite.

| Type | Champs principaux | Priorité |
| --- | --- | --- |
| Compte en ligne | URL, identifiant, mot de passe, Nom de fiche <br>Méthodes 2FA, codes de récupération, e-mail et téléphone de récupération, abonnement lié, souhait (garder / fermer / commémorer) | M |
| Appareil | Type, modèle, code de déverrouillage, biométrie active, comptes liés, liste des applications, emplacement physique | S |
| Secret hors ligne | Nature (phrase de récupération, PIN), emplacement physique, procédure de restauration | S |
| Contrat / assurance | Organisme, numéro, interlocuteur, document papier où ? | S |
| Contact utile | Nom, rôle (notaire, conseiller, comptable), coordonnées | S |
| Abonnement | Service, montant, moyen de paiement, à résilier ou à conserver | S |
| Volonté numérique | Texte libre (comptes à fermer, photos à garder, messages) | S |
| Pièce jointe | Scan, PDF, CSV de codes de récupération | C<br>??? taille maximale et impact sur la taille du fichier à décider |

**Criticité et couverture**

- **K-01 (S)** Chaque fiche porte un niveau de criticité à trois couleurs, affiché en haut de la fiche. Rouge = vital, des actions à faire (ex. Microsoft, compte en ligne) ; Orange = important sans être vital (ex. GitHub) ; Vert = sans enjeu (ex. Garmin). Absent de la maquette V0 : à ajouter comme champ de la fiche dans l'éditeur (la colonne CSV disparaît avec l'import).
- **K-02 (S)** Tableau de couverture : pourcentage de fiches « sécurisées » par niveau (ex. 75 % des vitales, 37 % des importantes, 0 % des secondaires). ??? Définir « sécurisée » : mot de passe + 2FA documentée + codes de récupération + procédure, selon le niveau ?

### 4.2 Modèles par service

- **F-01 (S)** Un modèle par service courant (Microsoft, Google, Apple, Amazon, AWS, GitHub, banques, Coinbase, Ledger, téléphone Android, iPhone) pose les bonnes questions : méthodes 2FA possibles, où trouver les codes de récupération, existe-t-il un contact légataire natif.
- **F-02 (S)** Chaque modèle signale ce qui manque : « codes de récupération non saisis », « biométrie sans code de secours ».
- **F-03 (S)** Un modèle générique couvre tout service sans modèle dédié.
- **F-04 (S)** Les modèles sont de simples fichiers de données ouverts, enrichissables par la communauté. ??? Format à choisir (TOML, JSON, YAML).
- **F-05 (S)** Chaque modèle renvoie vers la procédure officielle du service en cas de décès (ex. Google Gestionnaire de compte inactif, Apple Contact légataire).

### 4.3 Dépendances entre fiches

- **F-10 (M)** Une fiche déclare de quoi elle dépend : « 2FA GitHub = application Authenticator sur le téléphone », « codes GitHub stockés dans OneDrive Personal Vault ».
- **F-11 (M)** L'outil détecte les cycles et alerte. Cas fréquent : des codes de récupération rangés derrière la 2FA qu'ils sont censés contourner (ex. codes GitHub dans OneDrive Personal Vault, qui exige la 2FA Microsoft, qui passe par le téléphone).
- **F-12 (C)** Un graphe montre au titulaire le chemin d'accès à chaque compte critique en partant de zéro.

### 4.4 Procédures

- **F-20 (M)** Une procédure est une liste ordonnée d'étapes ; chaque étape peut citer une fiche (le secret s'affiche en un clic).
- **F-21 (M)** Le bénéficiaire peut cocher les étapes ; l'avancement est conservé (pas encore en V0 : les coches se perdent à la fermeture).
- **F-22 (M)** Le titulaire marque les procédures prioritaires (« commencer par ici »).
- **F-23 (S)** Bibliothèque de procédures types : reconstruire le téléphone, accéder aux comptes bancaires, déclarer le décès à l'assurance vie, conserver Microsoft 365 pour les photos, restaurer un Ledger, fermer ou commémorer un compte.
- **F-24 (C)** Étapes datées (ex. « renouveler avant le 15 mars »).

### 4.5 Notes privées du bénéficiaire

- **F-30 (M)** Le bénéficiaire peut ajouter une note par fiche, invisible des autres bénéficiaires et du titulaire.
- F-31 (M) ??? Stockage à décider. Le bénéficiaire ne modifie pas le fichier coffre, donc ses notes ne peuvent pas y être écrites. Piste : stockage local du navigateur + bouton « exporter mes notes » en fichier chiffré avec sa phrase de passe. Risque : notes perdues si le navigateur est vidé ou si l'on change d'appareil.
- **F-32 (M)** Vues par bénéficiaire (source unique, vues différentes) : voir 4.9.

### 4.6 Saisie et import

- F-40 (M) Le titulaire saisit dans le même fichier : ouvert avec sa phrase de passe, la page passe en mode édition. Pas d'outil séparé. Fait en V0 et en V1.
- F-41 (M) Ajouter, modifier, supprimer une fiche ; une procédure est optionnelle. La suppression demande une confirmation. Fait en V0 et en V1.
- F-42 (M) Enregistrer = télécharger un nouveau fichier kinlight\_vault\_Prénom\_NOM\_AAAAMMJJ\_HHMMSS.html, au nom du titulaire, pour qu'un bénéficiaire distingue les coffres qu'il reçoit (décidé le 16 décembre 2026). L'interface dit « Save », jamais « download ». Un bandeau signale les modifications non enregistrées, et la page avertit avant qu'elles soient perdues (verrouillage, fermeture, rechargement). Après un enregistrement, la page nomme le nouveau fichier et dit qu'il remplace celui qui a été ouvert. Si le titulaire verrouille puis rouvre la même page, elle ouvre le dernier coffre enregistré, et non celui du fichier d'origine : sinon il verrait l'ancien contenu, et l'enregistrement suivant effacerait ses modifications (décidé le 16 décembre 2026). Une page rechargée rouvre toujours son propre fichier. Fait en V0 et en V1.
- F-43 (M) Premier lancement : écran « créer mon coffre » qui affiche la phrase de passe du titulaire, tirée au hasard, la fait noter puis retaper, et avertit qu'elle est irrécupérable. Le nom du titulaire se corrige pendant la création, sans changer la phrase de passe ; une fois le coffre créé, il ne peut plus être modifié (limite acceptée le 16 décembre 2026). Fait en V1.
- F-44 (M) Langue, décidée le 16 décembre 2026. Tous les textes visibles sont en anglais américain (en-US) : interface web, outil en ligne de commande, messages d’erreur. Plus aucun texte d’interface n’est écrit en français. (M) L’interface web est prête pour d’autres langues dès le départ : tous ses textes sont dans un seul fichier, appelés par une clé (ex. invite.copy\_code), et aucun texte n’est écrit en dur dans les pages. Seul l’en-US est livré en V1 ; l’outil en ligne de commande reste en anglais. (C) Autres langues ensuite, le français en premier, par simple ajout d’un fichier de textes, langue choisie d’après le navigateur et modifiable. La liste de mots BIP-39 (phrases de passe, mots de contrôle) reste anglaise quelle que soit la langue de l’interface, car elle fait partie du format (S-04).
- F-47 (M) Texte seul, décidé le 17 décembre 2026. Les notes, les procédures et tous les autres champs d'une fiche (titre, URL, identifiant, mot de passe) ne contiennent que du texte, affiché tel qu'il a été saisi. Ni images, ni liens cliquables, ni formules (LaTeX, MathJax), ni schémas (Mermaid), ni Markdown, ni HTML : ce qui ressemble à du code ou à une mise en forme s'affiche comme des lettres, sans effet. Exemple : une note qui contient `<img src="x">`, `$$x^2$$` ou `https://banque.example` montre exactement ces caractères, et l'adresse n'est pas cliquable. Raisons : une page qui interprète du contenu peut être détournée par un contenu piégé ; elle doit rester lisible sans bibliothèque pendant des décennies, hors ligne ; et la page ne charge rien du réseau (A-03, L-02). Seul le retour à la ligne compte comme structure : une étape par ligne dans une procédure. Rejeté : un sous-ensemble de Markdown sans images ni formules (il faudrait une bibliothèque, et chaque nouvelle syntaxe rouvrirait la question). Fait en V1 par construction : la page pose le contenu comme du texte, jamais comme du HTML. Vérifié à la main le 16 décembre 2026 ; un test automatique reste à écrire.
- F-48 (M) Adresse web, décidé le 17 décembre 2026. Quand le champ « Web address » n'est pas vide et mal formé, la page affiche un avertissement sous le champ, sans empêcher d'enregistrer. Bien formée : http:// ou https:// facultatif, puis un nom avec au moins un point, puis port et chemin facultatifs, sans espace. Exemple : « microsoft.com », « https://account.microsoft.com/login » et « http://192.168.1.1 » passent ; « microsoft », « https:// » et « micro soft.com » avertissent. Raison : le champ peut contenir autre chose qu'une adresse (nom d'une appli, « voir le courrier du 3 mars »), et on ne bloque jamais l'enregistrement d'un coffre pour cela. Rejetés : refuser l'entrée (la personne ne pourrait plus noter ce qui n'est pas une adresse) et corriger seule (la page changerait ce qui a été tapé). Aucune vérification en ligne : l'adresse n'est pas jointe, et le coffre doit fonctionner hors ligne. Fait en V1.
- F-45 (C) Import CSV des mots de passe exportés des navigateurs (Chrome, Edge, Firefox, Bitwarden), souvent plusieurs centaines, avec choix des colonnes et aperçu.
- F-46 (S) Recherche plein texte et filtres (criticité, type de fiche).

### 4.7 Assistants guidés pour le titulaire

**Hors v0.** À traiter une fois que les fiches et procédures des mots de passe fonctionnent.

Le titulaire ne remplit pas un formulaire vide : des assistants lui posent les questions dans l'ordre, et chaque réponse crée ou complète des fiches et des procédures.

- **W-01 (C)** Audit initial imposé à la première connexion : un « expert » prend le titulaire par la main et fait l'inventaire avec lui, au-delà des mots de passe (téléphone, 2FA, appareils). Il se termine par un rapport : ce qui est couvert, ce qui manque, par niveau de criticité. Les autres assistants sont proposés ensuite, selon les réponses.
- **W-02 (C)** Chaque question accepte trois réponses : une valeur, « ne s'applique pas », ou « je ne sais pas encore ».
- **W-03 (C)** « Je ne sais pas encore » crée une tâche à faire et propose un rappel (par défaut dans 1 semaine). ??? Canal du rappel sans serveur : fichier calendrier .ics à télécharger, e-mail pré-rédigé, simple liste au prochain lancement ?
- **W-04 (C)** Un score de complétude par assistant et pour tout le coffre (ex. « 7 points bloquants, 12 à compléter »).
- **W-05 (C)** Les assistants sont, comme les modèles, des fichiers de données ouverts et enrichissables.
- **W-06 (C)** Rejouer un assistant régulièrement pour détecter ce qui a changé (nouveau téléphone, nouvelle banque). ??? Périodicité.

| Assistant | Exemples de questions |
| --- | --- |
| Appareils | Combien de téléphones, d'ordinateurs, de tablettes ? Pour chacun : code de déverrouillage, biométrie activée (oui = code de secours obligatoire), chiffrement (BitLocker, FileVault) et clé de récupération, comptes ouverts dessus, emplacement physique |
| Téléphone et ligne | Opérateur, numéro, titulaire de l'abonnement, code PIN et PUK de la SIM, eSIM ou SIM physique, liste des applications importantes (banques, Authenticator), sauvegarde cloud activée ? |
| Double authentification | Pour chaque compte critique : méthodes 2FA, application utilisée, sauvegarde de l'application, codes de récupération générés et où ? Un appareil déjà connecté à la maison permet-il d'entrer sans le téléphone ? |
| Dispositifs officiels | Google Gestionnaire de compte inactif configuré ? Apple Contact légataire désigné ? Bitwarden ou autre accès d'urgence ? |
| Banques et argent | Banques, comptes joints ou individuels, conseiller, assurance vie, cryptomonnaies et portefeuille matériel |
| Abonnements | Lesquels garder (stockage des photos), lesquels résilier, moyen de paiement |
| Papiers et contacts | Où sont le livret de famille, les contrats, le testament ; notaire, avocat, comptable |
| Volontés | Comptes à fermer, à commémorer, photos à transmettre, messages |

Ordre proposé de l'inventaire : 1. administrations (impôts, France Travail, sécurité sociale, retraite) ; 2. banques et assurances ; 3. comptes en ligne ; 4. matériel informatique et connecté (téléphone, tablette, PC, NAS, caméras, alarme, box internet) ; 5. vie courante (codes d'entrée, digicode du voisin, clés, boîte aux lettres). ??? Liste à compléter et à adapter par pays.

### 4.8 Procédure d'urgence intégrée : titulaire décédé, téléphone détruit

**Hors v0.** À traiter en v1 ou plus tard.

Le pire cas sert de procédure par défaut, affichée en premier au bénéficiaire. L'outil la pré-remplit avec les fiches du coffre ; les étapes sans fiche correspondante apparaissent comme manques chez le titulaire.

1. **Ne pas résilier la ligne mobile.** Tant qu'elle existe, les codes par SMS restent possibles. ??? À vérifier opérateur par opérateur : une source affirme qu'une nouvelle SIM au même numéro s'obtient avec l'acte de décès ; [une autre](https://memomori.fr/2fa-authenticator-totp-apres-deces/) dit que le maintien de la ligne est rare et passe par une demande motivée du notaire.
2. **Chercher un appareil déjà connecté.** Ordinateur, tablette ou navigateur de la maison encore ouvert sur la messagerie, le cloud ou le gestionnaire de mots de passe : il évite souvent la 2FA.
3. **Ouvrir le coffre** et suivre les fiches des comptes critiques (codes de récupération, codes de secours).
4. **Prévenir la banque** pour geler les comptes individuels et arrêter les prélèvements.
5. **Comptes sans accès : procédures officielles**, avec acte de décès et justificatif de lien :
   - Google : [formulaire pour un utilisateur décédé](https://support.google.com/accounts/troubleshooter/6357590?hl=fr) (fermer le compte, récupérer des fonds ou des données) ; délai annoncé de 4 à 12 semaines selon [Memomori](https://memomori.fr/2fa-authenticator-totp-apres-deces/).
   - Apple : sans Contact légataire, l'accès aux données exige une décision de justice, d'autres documents pouvant être acceptés en France ; la suppression du compte se demande avec l'acte de décès et lève le verrouillage d'activation ([Apple](https://support.apple.com/fr-fr/102431)).
   - Microsoft : sans identifiants, décision de justice ; compte gelé après 1 an, supprimé après 2 ans d'inactivité (section 9).
   - Samsung et autres : ??? procédure non vérifiée.
6. **Solliciter le notaire** pour obtenir les décisions de justice exigées (Apple, Microsoft).
7. **En cas d'accident : garder l'épave du téléphone**, utile pour l'enquête ou l'assurance. ??? Source non vérifiée.

??? Adapter cette procédure par pays : elle ne vaut que pour la France à ce stade.

### 4.9 Vues par bénéficiaire

Le coffre reste unique, mais chaque bénéficiaire ne voit que les entrées que le titulaire lui a ouvertes. Exemple : le conjoint voit tout ; un ami ingénieur ne voit que GitHub.

- V-01 (M) Un nouveau bénéficiaire ne voit que ce que le titulaire lui a coché. Un bénéficiaire sans fiche cochée ouvre un coffre vide. Fait en V0 et en V1.
- V-02 (M) Chaque fiche porte une liste de cases « Visible par », un bénéficiaire par ligne (« Prénom NOM »). Fait en V0 et en V1. La colonne CSV « visible\_par » est abandonnée.
- V-03 (M) Invariant : dès qu'il existe au moins un bénéficiaire, chaque fiche est visible par au moins une personne ; sinon l'enregistrement est refusé et la fiche orpheline est signalée. Fait en V0 et en V1. À l'ajout d'un bénéficiaire, le formulaire liste déjà les fiches que personne ne verrait, sans empêcher l'ajout : une autre personne peut être ajoutée avant d'enregistrer (décidé le 16 décembre 2026). Un mécanisme plus élaboré (bénéficiaire principal par défaut) est reporté.
- V-04 (M) Une procédure n'a pas de visibilité propre : elle suit sa fiche. Une procédure qui cite d'autres fiches n'est utile qu'à qui les voit toutes ; le récapitulatif V-07 le montre au titulaire.
- V-05 (M) Un seul fichier pour tout le monde, des vues différentes : chaque fiche a sa propre clé, rangée dans le « tiroir » de chaque personne autorisée (S-03). Fait en V0. L'ancienne règle « un export par bénéficiaire » est abandonnée.
- V-06 (M) Conséquence acceptée de V-05 : sans phrase de passe, on peut compter les personnes et les fiches et estimer leur taille. Rien d'autre (titres, noms, secrets) n'est lisible.
- V-07 (S) Tableau récapitulatif pour le titulaire : qui voit quoi. En V0 : la carte Bénéficiaires affiche le nombre de fiches vues par chacun, et le titulaire peut afficher le coffre « comme » un bénéficiaire.
- V-08 (M) Bénéficiaires identifiés par NOM et Prénom obligatoires, affichés « Prénom NOM », triés par nom ; homonyme refusé (casse ignorée). Ajout, modification, suppression et changement de phrase de passe. Fait en V0 ; en V1, seul l'ajout est fait.
- V-09 (M) 999 bénéficiaires au plus (une seule constante, MAX\_BENEFICIARIES, facile à ajuster) ; avertissement au-delà de 10, où le risque de confusion augmente. Fait en V0 et en V1.
- V-10 (M) Backlog : avec beaucoup de bénéficiaires (ex. 50), la liste de cases « Visible par » n'est plus utilisable. Elle devient une liste déroulante à choix multiples, avec défilement et champ de recherche par nom ou prénom ; les personnes cochées restent visibles en tête ou en résumé (« 3 bénéficiaires : … »).

### 4.10 Remise de la phrase de passe : procédure d'invitation

La page tire au hasard la phrase de passe du bénéficiaire sur son propre appareil, et le titulaire ne la connaît jamais : aucun secret ne circule. Le bénéficiaire ne la choisit pas, comme avec un portefeuille Ledger, car une phrase inventée par une personne est souvent facile à deviner. Proposée et jugée bonne le 16 décembre 2026, cette procédure reste à tester avec de vraies personnes.

Principe : la page tire de la phrase de passe du bénéficiaire un code d'invitation (une clé publique), qu'il envoie en clair au titulaire. Le titulaire s'en sert pour ranger dans le fichier les clés des fiches que ce bénéficiaire peut voir. Seule la phrase de passe permet de les ressortir.

**La procédure, identique pour tout le monde**

1. Le titulaire envoie le fichier Kinlight (e-mail, clé USB ou en mains propres). Ce fichier ne contient rien de lisible pour l'invité.
2. L'invité ouvre le fichier. L'écran distingue deux blocs séparés : « j'ai ma phrase de passe » (avec un indice grisé dans le champ) et « je suis invité(e) », avec un bouton « Démarrer » (en-US : « Start », clé invite.start\_button). Il clique « Démarrer », lit l'écran qui annonce les 4 éléments (phrase de passe, code d'invitation, mots de contrôle, nouveau fichier), puis « Tirer ma phrase de passe » (en-US : « Draw my passphrase »), reçoit sa phrase de passe (6 mots tirés au hasard, imposés), la note sur une carte, puis la retape pour vérifier sa copie.
3. La page affiche un code d'invitation et un bouton « Copier le code » (en-US : « Copy the code », clé invite.copy\_code), et la liste de la suite, dans l'ordre : envoyer le code, fermer le fichier en le gardant, rouvrir au moment de l'appel, ouvrir le nouveau fichier puis supprimer le premier. Les 4 mots de contrôle sont déjà sur cet écran, y compris à la première visite, et l'écran est le même au retour. L'invité l'envoie par e-mail ou SMS, en clair : ce n'est pas un secret. La page n'ouvre pas d'e-mail elle-même, car elle ne peut pas savoir quelle messagerie la personne utilise (décidé le 16 décembre 2026). L'invité peut ensuite fermer la page : s'il rouvre le fichier, clique « Démarrer » dans le bloc « Je suis invité(e) » puis « J'ai déjà ma phrase de passe sur papier » (en-US : « I already have my passphrase on paper ») et la retape, il retrouve le même code et les mêmes mots de contrôle.
4. Au téléphone, l'invité lit les 4 mots de contrôle affichés par sa page ; le titulaire vérifie que son éditeur affiche les mêmes. Les deux voix servent de signature : personne n'a remplacé le code en route.
5. Dans « Ajouter un bénéficiaire », où il a collé le code, le titulaire saisit prénom et nom, coche les fiches visibles et ajoute la personne, puis enregistre. L'ajout seul ne change pas le fichier : plusieurs ajouts et modifications tiennent dans un seul enregistrement (décidé le 16 décembre 2026).
6. La page nomme les personnes ajoutées à qui envoyer le nouveau fichier. Le titulaire l'envoie (un fichier, pas un code). L'invité l'ouvre avec sa phrase de passe : c'est fini. Le premier fichier, lui, refuse toujours cette phrase de passe.

Une fois le nouveau fichier ouvert, l'invité peut supprimer le premier : il ne contient rien de lisible pour lui et ne s'ouvrira jamais avec sa phrase de passe, donc le garder ne sert qu'à se tromper de fichier un jour. La page ne peut pas le supprimer à sa place (un navigateur ne peut pas effacer un fichier). Il n'a aucune clé privée à garder : sa phrase de passe est sa clé, recalculée à chaque ouverture.

**Selon la personne**

| Cas | Déroulé |
| --- | --- |
| Conjoint sans compétence technique | Étapes 2 et 5 côte à côte sur l'ordinateur du titulaire ; c'est le conjoint qui note et retape sa phrase de passe, sans que le titulaire la voie. Le code passe d'un onglet à l'autre par copier-coller, sans écran spécial, et la comparaison des mots de contrôle est inutile. |
| Proche technique à distance | Les 6 étapes, en autonomie. |
| Personne âgée à distance | Les 6 étapes, guidée au téléphone par le titulaire. Elle fait seule une chose : écrire sur sa carte la phrase de passe affichée, puis la retaper. Repli : en personne à la prochaine visite. |

**Exigences**

- I-01 (M) La phrase de passe du bénéficiaire est imposée : 6 mots tirés au hasard par la page. Il ne peut ni la choisir ni la modifier. Le titulaire ne la voit jamais, même en personne. Fait en V1.
- I-02 (M) Règle d'or : le fichier et la phrase de passe ne passent jamais par le même canal.
- I-03 (M) Le code d'invitation peut circuler en clair ; aucun terme technique (« clé publique ») dans l'interface. Fait en V1.
- I-04 (M) 4 mots de contrôle dérivés du code, affichés des deux côtés, vérifiés de vive voix. S'ils diffèrent, l'invité vérifie d'abord ses 6 mots sur son papier, sans les lire ; s'ils diffèrent encore, on arrête. Fait en V1.
- I-05 (M) Phrase de passe perdue : le bénéficiaire refait une invitation ; le titulaire le réintègre au prochain enregistrement.
- I-06 (M) Générateur de phrases de passe : une seule phrase de 6 mots, en majuscules, séparés par des tirets, tirés de la liste anglaise BIP-39 (2048 mots, 66 bits). Fait en V1.
- I-07 (C) Double de secours sous enveloppe chez le notaire.
- I-08 (M) Tests réels avant de figer : un conjoint en personne, une personne âgée guidée au téléphone ; noter les blocages et le temps passé. Mesurer en particulier la recopie et la saisie des 6 mots anglais de la phrase de passe (S-04), et vérifier que personne ne confond phrase de passe et mots de contrôle (I-09).
- I-09 (M) L’interface ne laisse pas confondre les 4 mots de contrôle et les 6 mots de la phrase de passe, tous tirés de la même liste anglaise. Mots de contrôle : pas un secret, n’ouvrent rien, à lire à voix haute. Phrase de passe : secrète, ne jamais la lire au téléphone ni l’envoyer. Titres, consignes et présentation visuelle différents sur chaque écran. Fait en V1 : phrase de passe en majuscules avec tirets dans un cadre noir ; mots de contrôle en minuscules, numérotés, chacun dans une pastille bleue.

## 5. Biométrie, téléphone, 2FA : les trous dans la raquette

Le téléphone est le point de défaillance unique : il porte la 2FA, les validations bancaires et l'application Authenticator (ou similaire). Règle de base : **toute biométrie doit avoir un code de secours enregistré dans le coffre**, car un doigt ou un visage ne se transmet pas.

### 5.1 Ce qui est acquis

- **B-01 (M)** Le code de déverrouillage du téléphone est le secret le plus critique : fiche « Appareil » obligatoire, mise en avant en tête du coffre.
- **B-02 (M)** Chaque fiche qui mentionne empreinte, Face ID ou Windows Hello exige le code de secours correspondant (PIN téléphone, PIN Windows Hello, code de l'application bancaire). Sinon, alerte rouge.
- **B-03 (M)** Chaque compte 2FA liste ses méthodes (SMS, application, clé physique, notification) et ses codes de récupération ; absence = alerte.
- **B-04 (M)** Procédure type « Reconstruire le téléphone » : carte SIM et code PIN SIM, compte Google ou Apple, liste des applications installées, réenrôlement de chaque banque, restauration de l'Authenticator.

### 5.2 Points ouverts

| Sujet | Problème | ??? À décider |
| --- | --- | --- |
| Empreinte / Face ID sur le téléphone | Au redémarrage, Android et iOS exigent le code, pas la biométrie. Le code suffit donc, mais le bénéficiaire doit le savoir. | ??? Faut-il une procédure « premier allumage » qui explique cela ? |
| Application Authenticator (Microsoft) | Déverrouillée par empreinte ; sa sauvegarde cloud dépend du compte Microsoft ou Apple. | ??? Sauvegarde cloud activée ou non ? Exporter les graines TOTP dans le coffre (risque : tout est au même endroit) ? |
| Validation bancaire sur le téléphone | Les banques lient l'application à un appareil. Sur un nouveau téléphone, réenrôlement par SMS, courrier ou conseiller. | ??? Recenser par banque la procédure de réenrôlement et celle en cas de décès (souvent : agence + acte de décès). |
| Carte SIM / numéro | Les SMS de récupération supposent que la ligne reste active. | ??? Procédure « garder la ligne active » chez l'opérateur après décès ? |
| Codes de récupération des comptes critiques | Beaucoup de titulaires ne les ont jamais générés, ou ne savent plus où ils sont. | ??? L'outil fournit-il, service par service, un guide pas à pas pour les générer ? |
| Dépendance circulaire (ex. GitHub → OneDrive → Microsoft 2FA → téléphone) | Les codes de secours deviennent inaccessibles si le téléphone est perdu. | ??? Recopier les codes critiques directement dans le coffre (recommandé) ? |
| Windows Hello / PC | Le PC est-il ouvert par PIN, empreinte, visage ? BitLocker ? | ??? Ajouter une fiche « Ordinateur » avec clé de récupération BitLocker (stockée dans le compte Microsoft : encore une dépendance). |
| Clés physiques (YubiKey, passkeys) | Une passkey est liée à un appareil ou à un compte de synchronisation. | ??? Comment documenter les passkeys, de plus en plus courantes ? |
| Ledger | Phrase de 24 mots + PIN de l'appareil ; perte = fonds perdus. | ??? Phrase dans le coffre numérique, ou seulement l'emplacement de la copie papier ? |
| Usurpation de la personne décédée | Se connecter au compte d'un défunt peut être contraire aux conditions des services. | ??? Avertissement juridique à afficher ; privilégier les procédures officielles quand elles existent. |

Le principe proposé : pour chaque compte critique, l'outil calcule un **chemin d'accès à froid** (téléphone perdu, aucun appareil disponible) et signale s'il n'existe pas.

## 6. Architecture : un fichier autonome

Le coffre est un seul fichier HTML autonome : interface, moteur de déchiffrement et données chiffrées dans la même page. Il s'ouvre par double-clic, hors ligne, dans n'importe quel navigateur récent, téléphone compris. Il n'y a ni serveur, ni hébergement, ni application à installer.

Le titulaire ouvre le fichier avec sa phrase de passe, le modifie, puis l'enregistre : la page télécharge un nouveau fichier, qui remplace l'ancien. Il en distribue des copies identiques ; chaque bénéficiaire y voit sa propre vue.

- A-01 (M) V0 : HTML et JavaScript sans framework, WebCrypto du navigateur pour AES-256-GCM, Argon2id par hash-wasm 4.13.0 (licence MIT, WebAssembly incorporé dans la page). (M) V1, décidée le 16 décembre 2026 : cœur en Rust (kinlight-core : format, chiffrement, invitation), compilé en WebAssembly pour la page (kinlight-wasm) et en outil en ligne de commande qui sert de décodeur (kinlight-cli) ; interface en HTML, CSS et JavaScript sans framework, avec tous ses textes dans un seul fichier (F-44) ; un outil de construction assemble le tout en un seul fichier HTML. Le bénéficiaire ne voit jamais rien de technique.
- A-02 (M) Aucun hébergement : la piste GitHub Pages est abandonnée (longévité de l'hébergeur, coût, compte requis).
- A-03 (M) Un seul fichier autonome contient la page, le moteur et le coffre chiffré (bloc JSON dans la page). Il ne charge aucune ressource externe et fonctionne sans réseau. Fait en V0.
- A-04 (M) Version automatique et invisible pour le titulaire : horodatage UTC de l'enregistrement, au format AAAAMMJJ\_HHMMSS, repris à la fin du nom du fichier téléchargé, après le prénom et le nom du titulaire. Chaque fichier affiche sa version ; une valeur plus grande signifie un fichier plus récent. Cette règle tient même si l'horloge de l'appareil est en retard (décidé le 16 décembre 2026). Exemple : un coffre enregistré le 16 décembre 2026 à 11:25:43 est modifié sur un vieux téléphone qui se croit en 2024 ; avec l'heure du téléphone, le nouveau fichier semblerait plus ancien, et un bénéficiaire garderait l'ancien. La version est donc l'heure de l'appareil ou, si elle n'est pas postérieure à la version du coffre ouvert ou du dernier enregistrement, cette version plus une seconde (ici 20261216\_112544). La date n'est alors pas la vraie, mais l'ordre est juste. Au-delà d'une minute de retard, la page demande au titulaire de vérifier la date de son appareil. Refuser l'enregistrement a été écarté : un seul enregistrement fait avec une horloge réglée en 2031 bloquerait le coffre jusqu'en 2031.
- A-05 (M) Distribution des copies par les canaux existants : e-mail, clé USB, cloud personnel (OneDrive, Google Drive), dépôt chez un notaire. Testé en V0 : e-mail, clé USB sous Linux, OneDrive.
- A-06 (C) Impression papier des seuls secrets vitaux pour le notaire ou un coffre bancaire.
- A-07 (M) Pas de Git, pas de branches, aucun compte pour personne.
- A-08 (M) Le fichier est la seule source de vérité : le titulaire garde le dernier fichier enregistré comme référence ; il n'y a pas de « source » séparée.

**Points ouverts**

- ??? Comment le titulaire retrouve-t-il sa copie de référence la plus récente (plusieurs fichiers dans Téléchargements, sur OneDrive) ? Faut-il une consigne de rangement ?
- ??? Enregistrer depuis un téléphone : le téléchargement et la réouverture sont à vérifier.
- ??? Taille limite du fichier (les pièces jointes la feraient exploser ; certains webmails refusent au-delà de 20 à 25 Mo).
- ??? Firefox, Safari et iOS : non testés (contexte sécurisé exigé par WebCrypto, 64 Mo de mémoire pour Argon2id sur un vieux téléphone).

## 7. Sécurité et cryptographie

Aucune cryptographie maison : uniquement des algorithmes standard, documentés et publics, assemblés selon des normes publiées. Le détail exact, suffisant pour écrire un décodeur, est dans `docs/FORMAT-v1.md`.

**Ce qui est utilisé en V1 (format « kinlight-v1 »)**

| Étape | Algorithme | Norme |
| --- | --- | --- |
| Phrase de passe vers clé | Argon2id, 64 Mio, 3 passes, parallélisme 1, sel de 16 octets propre au coffre | RFC 9106 |
| Paire de clés de chaque personne (titulaire compris) | X25519, recalculée à partir de la phrase de passe | RFC 7748, RFC 9180 |
| Chiffrement du tiroir de chaque personne | HPKE : X25519, HKDF-SHA256, AES-256-GCM | RFC 9180 |
| Chiffrement de chaque fiche | AES-256-GCM, clé aléatoire de 256 bits par fiche et par enregistrement | NIST SP 800-38D |
| Empreinte du coffre et somme de contrôle du code d’invitation | SHA-256 | FIPS 180-4 |

Bibliothèques Rust : `argon2`, `aes-gcm` et `sha2` (projet RustCrypto), `x25519-dalek`, `hpke`. La bibliothèque `hpke` n’a pas d’audit formel connu, seulement une revue de sécurité par Cloudflare sur une version antérieure (0.8).

**Ordinateurs quantiques**

- Argon2id, SHA-256 et AES-256 résistent aux attaques quantiques connues. L'algorithme de Grover réduit la sécurité d’une clé AES de 256 bits à l’équivalent de 128 bits, ce qui reste hors de portée.
- X25519 ne résiste pas : un grand ordinateur quantique, qui n’existe pas aujourd’hui, pourrait retrouver une clé privée à partir de la clé publique.
- Conséquence : celui qui possède à la fois le fichier et le code d’invitation d’un bénéficiaire pourrait un jour ouvrir le tiroir de ce bénéficiaire, donc lire les fiches que cette personne voit, et elles seules.
- Le fichier seul ne suffit pas, car aucune clé publique de bénéficiaire ou de titulaire n’y est lisible. Le tiroir du titulaire n'est pas concerné, car sa clé publique ne circule jamais.
- Une variante résistante existe (X25519 combiné à ML-KEM-768), mais le code d’invitation passerait de 83 à environ 2000 caractères. Elle n'est pas retenue pour la V1.

**Exigences**

- S-01 (M) Dérivation de clé : Argon2id (RFC 9106), 64 Mio, 3 passes, parallélisme 1. Valeurs figées pour la V1, identiques à la V0 (ouverture en moins de 1 s sur PC et sur téléphone, Chrome mobile). Le sel est propre au coffre et ne change jamais : changer sel ou paramètres obligerait à réinviter tous les bénéficiaires. Prérequis : mesurer le temps d’ouverture dans le navigateur sur un téléphone d'entrée de gamme juste après kinlight-wasm, avant de construire l’interface web. Si c’est trop lent, c’est le dernier moment pour changer ces valeurs.
- S-02 (M) Chiffrement authentifié : AES-256-GCM, en V0 comme en V1. XChaCha20-Poly1305 n’est pas retenu : chaque clé de fiche ne sert qu’une fois, donc son avantage sur les nonces aléatoires est sans objet. La version du fichier est authentifiée : on ne peut pas faire passer une vieille copie pour une récente.
- S-03 (M) Chiffrement par enveloppe : chaque fiche a sa propre clé aléatoire. Chaque personne a un « tiroir » (slot), chiffré avec HPKE vers la clé publique tirée de sa phrase de passe, qui contient les clés des fiches qu'elle peut lire. Le tiroir du titulaire contient en plus la clé publique de chaque bénéficiaire et la table « qui voit quoi », ce qui lui permet de réenregistrer sans connaître leurs phrases de passe. En V0, il contenait leur clé secrète ; ce n’est plus le cas en V1.
- S-04 (M) Phrase de passe : générée et imposée par l'outil, pour le titulaire comme pour les bénéficiaires. 6 mots tirés au hasard dans la liste anglaise BIP-39 (2048 mots, 66 bits), en majuscules, séparés par des tirets, par exemple BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER. Aucune phrase de passe inventée par la personne n’est acceptée. À l’ouverture, seule la casse est tolérée, jamais un espace à la place d’un tiret. La liste fait partie du format : elle reste anglaise quelle que soit la langue de l’interface. Risque d’usage, à vérifier lors des tests réels (I-08) : recopier et retaper sans erreur 6 mots anglais en majuscules peut bloquer un bénéficiaire sans compétence technique ou non anglophone. Mesurer les erreurs de saisie et le temps passé avant de figer l’interface.
- S-05 (M) ZIP chiffré et ZIP classique rejetés (chiffrement faible ou mal implémenté selon les outils).
- S-06 (M) Rien ne quitte le navigateur en clair : pas de serveur, pas d'analyse d'audience, pas de ressource externe chargée par la page.
- S-07 (M) Chaque enregistrement tire de nouvelles clés de fiches et de nouveaux vecteurs d'initialisation, et mélange l'ordre des tiroirs et des fiches. Aucun nom n'apparaît en clair dans le contenu du fichier ; seul le nom du fichier porte celui du titulaire (F-42). Fait en V0.
- S-08 (M) Retrait d'un bénéficiaire : il garde l'accès aux anciennes copies qu'il possède (limite connue, aucune révocation possible). ??? Faut-il le signaler au titulaire et proposer de changer les mots de passe critiques ?
- S-09 (M) Garantie « zéro connaissance » : personne d'autre que les détenteurs d'une phrase de passe ne peut lire le coffre, car tout se passe dans le navigateur et aucune phrase de passe ni clé ne quitte l'appareil. Garantie vérifiable (code ouvert, pas de serveur), à expliquer en langage simple. ??? Audit de sécurité externe avant une diffusion publique ?
- S-10 (M) Mauvaise phrase de passe : un seul message, toujours le même quelle que soit la saisie. Il dit « Phrase de passe incorrecte. », puis conseille de vérifier qu'il n'y a pas d'espace avant ou après, car un copier-coller ou un clavier de téléphone peut en ajouter un (assouplissement décidé le 16 décembre 2026). La saisie n'est pas corrigée : un espace reste une erreur. Aucun autre indice sur la forme attendue (mots, tirets, longueur). Fait en V0, conseil sur les espaces ajouté en V1.
- S-11 (M) Le titulaire a sa propre phrase de passe, qui ouvre tout et permet de modifier. Il peut la changer. Perdue, le coffre est perdu : aucun mécanisme de récupération. Fait en V0.
- S-12 (S) Ce qui reste visible sans phrase de passe : prénom et nom du titulaire dans le nom du fichier (accepté le 16 décembre 2026, chacun peut renommer sa copie), date d’enregistrement, nombre de tiroirs (≈ personnes), nombre de fiches, et taille de chacun arrondie au Kio supérieur (V1).
- S-13 (M) Invitation (4.10) : le code d'invitation est une clé publique X25519 dérivée de la phrase de passe du bénéficiaire par Argon2id, accompagnée d'une empreinte du coffre et d'une somme de contrôle. Le titulaire chiffre le tiroir du bénéficiaire vers cette clé ; seule la phrase de passe permet de l'ouvrir. 4 mots de contrôle (liste anglaise BIP-39, 2048 mots, soit 44 bits) protègent contre la substitution du code. Ils sont calculés avec Argon2id, pour rendre très coûteuse la recherche d’un faux code donnant les mêmes mots. L’interface ne doit pas les laisser confondre avec la phrase de passe (I-09). Fait en V1.
- S-14 (M) Fiche abîmée : le bénéficiaire et le titulaire lisent les autres fiches, et l’interface les avertit clairement qu’une fiche (ou plusieurs) est abîmée et qu’il faut essayer une autre copie du coffre. Côté titulaire, l’enregistrement est bloqué tant qu’il n’a pas accepté explicitement de perdre cette fiche, car elle disparaîtrait des fichiers suivants. Le titre de la fiche abîmée ne peut pas être affiché, car il est chiffré avec elle. Fait en V1.

**Points ouverts**

- Phrase de passe d'un bénéficiaire perdue : il refait une invitation et le titulaire le réintègre au prochain enregistrement (I-05). ??? Plus tard : double sous enveloppe chez le notaire, partage de secret de Shamir entre bénéficiaires (ex. 2 sur 3) pour la phrase de passe du titulaire.
- ??? Modèle de menace à écrire : vol d'une clé USB ou d'un téléphone, boîte mail compromise, code d'invitation remplacé en route, bénéficiaire malveillant qui garde une vieille copie, cambriolage chez le notaire.

## 8. Longévité, ergonomie bénéficiaire, contraintes

Une copie du coffre doit pouvoir être ouverte dans 20 ou 30 ans, seul, par quelqu'un qui n'a jamais entendu parler de l'outil.

**Longévité**

- L-01 (M) Format ouvert et documenté : la spécification du conteneur (structure JSON, paramètres Argon2id, algorithmes, enveloppe) est publiée en clair. V0 : FORMAT.md, format « kinlight-v0 », marqué jetable avant la v1.
- L-02 (M) Le fichier ne dépend d'aucun réseau, d'aucune bibliothèque externe, d'aucun service. Fait en V0.
- L-03 (S) Une fiche « Comment ouvrir ce coffre si le fichier ne marche plus » imprimable, décrivant le format pour un informaticien futur.
- L-04 (C) Impression papier lisible sans aucun outil pour les secrets vitaux.
- L-05 (M) Un décodeur indépendant, écrit à partir de la seule spécification et sans code commun avec la page, relit le fichier. V0 : tools/decrypt.mjs (Node.js, une soixantaine de lignes), testé avec succès le 16 décembre 2026. Tout langage disposant d'Argon2id et d'AES-GCM peut faire de même.
- L-06 (M) Autonomie du projet : aucune dépendance à un outil tiers susceptible de disparaître (StatiCrypt écarté après le V(-1)) ; seules des bibliothèques standard, copiées dans le projet avec leur licence.

**Ergonomie du bénéficiaire**

- **E-01 (M)** Une seule action pour ouvrir : double-clic ou lien, puis saisie de la phrase de passe. Ouverture mesurée en V0 : moins de 1 s sur téléphone.
- **E-02 (M)** Page d'accueil « Par où commencer » : les 3 à 5 procédures prioritaires, dans l'ordre.
- **E-03 (M)** Vocabulaire non technique ; aucun terme comme WASM, Argon2, JSON, hash.
- **E-04 (M)** Lisible sur téléphone, tablette et ordinateur ; gros boutons, contraste élevé.
- **E-05 (S)** Bouton « copier » à côté de chaque mot de passe ; masquage par défaut.
- **E-06 (S)** Message d'accueil personnel du titulaire.
- ??? Tests utilisateurs : faire ouvrir le prototype par un proche réel sans aide, et chronométrer.

**Contraintes**

- **C-01 (M)** Gratuit pour le titulaire et les bénéficiaires.
- **C-02 (M)** Pas d'application native à installer.
- **C-03 (M)** Navigateurs récents : Chrome, Edge, Firefox, Safari (iOS compris). Testés en V0 : Chrome et Edge sur PC, Chrome mobile, un navigateur sous Linux depuis une clé USB. Firefox et Safari non testés. ??? Version minimale à fixer.
- **C-04 (S)** Code ouvert. ??? Licence à choisir (MIT, Apache-2.0, GPL).

## 9. Comparatif des outils existants

Aucun outil vérifié ne combine les quatre besoins clés : procédures à cocher, modèles par service avec détection des manques, export hors ligne autonome et bénéficiaire sans compétence. Construire est donc justifié, à condition de réutiliser des briques standard et de s'appuyer sur les dispositifs officiels des grands services plutôt que de les remplacer.

| Outil | Coût | Ce que reçoit le bénéficiaire | Procédures | Hors ligne, longévité | Limite principale |
| --- | --- | --- | --- | --- | --- |
| [Bitwarden Emergency Access](https://bitwarden.com/help/emergency-access/) | Compte Premium ou Familles payant (tarif non vérifié ???) | Lecture du coffre ou prise de contrôle, après un délai fixé par le titulaire | Non (notes libres) | Dépend du service Bitwarden | Le bénéficiaire doit créer un compte Bitwarden : obstacle pour un profil zéro technique |
| [Google Gestionnaire de compte inactif](https://support.google.com/accounts/answer/3036546?hl=en) | Gratuit | Jusqu'à 10 personnes ; e-mail et lien de téléchargement des données choisies, après une période d'inactivité | Non | Données Google seulement | Ne couvre que Google ; délai d'inactivité, pas d'accès immédiat |
| [Apple Contact légataire](https://support.apple.com/103128) | Gratuit | Photos, notes, mails, iCloud Drive, sauvegardes, après vérification par Apple | Non | Données iCloud seulement | Exclut le trousseau iCloud (mots de passe) et les achats |
| [Microsoft (décès)](https://support.microsoft.com/en-us/topic/ebbd2860-917e-4b39-9913-212362da6b2f) | Gratuit | En général rien sans les identifiants ; décision de justice sinon (procédure simplifiée en Allemagne et aux Pays-Bas) | Non | Compte fermé après 2 ans d'inactivité ; OneDrive gelé après 1 an | Aucun dispositif de légataire : les identifiants doivent être dans le coffre |
| [1Password](https://support.1password.com/family-recovery-plan) | Payant | Kit d'urgence imprimable ; récupération par un organisateur du compte Familles | Non | Dépend du service 1Password | Pas de fonction native de contact légataire |
| [KeePass / KeePassXC](https://keepass.info/help/kb/kdbx_4.html) + papier | Gratuit, libre | Le fichier KDBX et sa phrase maître | Non (notes libres) | Format KDBX 4 documenté, Argon2 et ChaCha20 | Il faut installer un logiciel : difficile pour un profil zéro technique |
| [ReMemory](https://github.com/eljojo/rememory) | Gratuit, Apache-2.0 | Un fichier recover.html autonome + une part de clé (Shamir, ex. 3 sur 5) | Non (renvoie vers une liste de contrôle séparée) | Excellent : s'ouvre hors ligne, chiffrement age | Transmet des fichiers, pas des fiches ni des procédures |
| [LastSignal](https://linuxiac.com/lastsignal-is-a-new-open-source-dead-mans-switch-you-can-self-host/) | Gratuit, auto-hébergé | Messages envoyés par e-mail si le titulaire ne confirme plus être actif | Non | Exige un serveur et un relais e-mail en fonctionnement | Serveur à maintenir ; inutile pour un accès immédiat |

**Ce qu'on en retient pour le projet**

- ReMemory valide l'approche « fichier HTML autonome qui déchiffre dans le navigateur » et apporte une idée : le partage de secret de Shamir comme secours à la phrase perdue (voir section 7). Décidé : un format maison documenté (kinlight-v0), seul capable de donner des vues différentes dans un même fichier, et relu par un décodeur indépendant.
- Les dispositifs Google et Apple sont gratuits et officiels : l'outil doit proposer de les activer dans les fiches Google et Apple, en complément.
- Microsoft n'a aucun dispositif de légataire et ferme le compte après 2 ans : la procédure « garder Microsoft 365 pour les photos » est critique et doit figurer parmi les procédures prioritaires.
- Les gestionnaires de mots de passe (Bitwarden, 1Password, KeePass) stockent bien les secrets mais aucun ne guide vers les procédures ni ne détecte les dépendances (2FA, téléphone).
- ??? Vérifier s'il existe des services commerciaux de « testament numérique » français ou européens qui gèrent les procédures (non couverts par cette recherche).

Comparatif détaillé des plateformes, gestionnaires et services : Comparatif existant

Recherche faite le 10 décembre 2026.

## 10. Points ouverts (???)

Les cinq bloquants du prototype sont levés, sauf le stockage des notes du bénéficiaire. Les autres décisions et le backlog V0 suivent.

**Bloquants pour le prototype**

- [x] Saisie du titulaire : dans le même fichier, mode édition ouvert par sa phrase de passe (F-40).
- [ ] Stockage des notes privées du bénéficiaire (F-31).
- [x] Phrase de passe perdue d'un bénéficiaire : nouvelle invitation (I-05) ; notaire et Shamir plus tard (section 7).
- [x] Format du conteneur : maison, documenté, relu par un décodeur indépendant (L-01, L-05).
- [x] Paramètres : Argon2id 64 Mio / 3 passes, AES-256-GCM, retenus et figés pour la V1 (S-01, S-02).

**Téléphone, biométrie, 2FA**

- [ ] Guides pas à pas pour générer les codes de récupération des principaux services.
- [ ] Conseils automatiques pour casser une dépendance circulaire détectée.
- [ ] Authenticator : sauvegarde cloud ou export des graines TOTP dans le coffre.
- [ ] Procédure de réenrôlement et de décès, banque par banque.
- [ ] Garder la ligne téléphonique active après décès.
- [ ] Fiche Ordinateur : Windows Hello, clé BitLocker.
- [ ] Documentation des passkeys et clés physiques.
- [ ] Portefeuilles crypto matériels (Ledger, Trezor) : phrase dans le coffre numérique ou seulement sur papier.
- [ ] Procédure « premier allumage du téléphone ».

**Produit et usage**

- [ ] Option « accès différé » pour d'autres titulaires (section 3).
- [ ] Rappel de mise à jour du coffre : périodicité et canal.
- [ ] Taille maximale du fichier ; pièces jointes.
- [ ] Retrait d'un bénéficiaire : alerte et rotation des mots de passe critiques (S-08).
- [ ] Avertissement juridique (connexion au compte d'un défunt).
- [ ] Format des modèles, licence, navigateurs minimaux. La langue est décidée (F-44).
- [ ] Kinlight : vérifier marque, domaine et nom de dépôt (section 11).
- [ ] Canal des rappels « je ne sais pas encore » sans serveur (W-03).
- [ ] Maintien de la ligne mobile après décès : règles réelles des opérateurs (section 4.8).
- [ ] Procédure d'urgence pour les pays autres que la France.
- [ ] Rangement de la copie de référence du titulaire et enregistrement depuis un téléphone (section 6).

**Backlog V0**

- [ ] Mesurer l’ouverture sur un téléphone d’entrée de gamme, juste après kinlight-wasm et avant l’interface web (S-01).
- [ ] Valider le mot anglais pour « fiche » (« entry » proposé) et les libellés en-US de la section 2 (issue 1 du dépôt).
- [ ] Créer le fichier de textes en-US de l’interface web, avec une clé par texte (F-44).
- [ ] Tester la procédure d'invitation (4.10) avec de vraies personnes (S-13) ; les écrans sont faits.
- [x] Générateur de phrases de passe (I-06).
- [ ] « Visible par » en liste déroulante à choix multiples avec recherche, indispensable au-delà d'une dizaine de bénéficiaires (V-10).
- [x] Renommer « Enregistrer (télécharger) » en « Enregistrer » (F-42).
- [x] Écran « créer mon coffre » au premier lancement (F-43).
- [ ] Champ criticité Rouge / Orange / Vert dans la fiche (K-01).
- [ ] Enregistrer les étapes cochées et les notes du bénéficiaire (F-21, F-31).
- [ ] Tester Firefox et Safari / iOS (C-03).
- [ ] Plus tard : import CSV (F-45), Git embarqué et page en ligne (abandonnés pour l'instant).

## 11. Nom du produit (???)

Le nom doit se prononcer sans hésitation en anglais américain, évoquer la transmission plutôt que la mort, et rester libre. Quatre candidats, vérifiés seulement par une recherche web rapide le 10 décembre 2026 (aucune recherche de marque déposée ni de nom de domaine).

| Candidat | Prononciation (US) | Idée | Conflit repéré |
| --- | --- | --- | --- |
| Torchpass | TORCH-pass | « Passer le flambeau » | Aucun à l'identique ; [TorrinPass](https://torrinpass.pages.dev/), gestionnaire de mots de passe au nom proche |
| Kinlight | KIN-lite | Une lumière laissée aux proches | Aucun repéré |
| Heirkey | AIR-kee | La clé de l'héritier | Aucun à l'identique ; [imKey HeirBOX](https://imkey.im/products/imkey-heirbox-s1), produit crypto d'héritage au nom proche. Le « h » muet peut dérouter un francophone |
| Handover | HAND-oh-ver | La passation | Mot courant, donc difficile à protéger et à trouver dans un moteur de recherche |

Écartés après recherche : Passdown ([Final Pass Down](https://apps.apple.com/cd/app/final-pass-down/id6745409619) existe), KinVault ([KinVault Locklight](https://apps.apple.com/app/id6743123622) existe), Afterkey (proche d'[Afterpass](https://play.google.com/store/apps/details?id=com.afterpass.app), déjà sur le Play Store).

Nom retenu : **Kinlight**, prononçable aussi bien par un Américain que par un francophone. ??? Vérifier la marque (USPTO, EUIPO, INPI), le domaine .com ou .app et le nom de dépôt GitHub.
