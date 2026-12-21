# Testing for alpha.4

Status: open

## History
* 2026-12-xx : 
* 2026-12-17 : Test PC & Mobile
* 2026-12-16 : Initial document


## Ce que « alpha » veut dire ici
- **Qui** : toi d'abord, puis 2 ou 3 proches que tu accompagnes.
- **Données fausses uniquement** : le format n'est pas figé avant `0.1.0`. Un coffre créé aujourd'hui pourrait ne plus s'ouvrir avec une version suivante, et il n'y a pas eu d'audit.
- **Il manque encore des fonctions** : renommer ou retirer un bénéficiaire, remplacer une phrase de passe perdue, cocher les étapes d'une procédure.

## Dans quel ordre
1. **Toi seul, PC + vieux Galaxy** : surtout la vraie copie du code et l'ouverture du fichier depuis la messagerie. Si ça bloque ici, inutile de déranger un proche.
2. **Un proche à côté de toi.**
3. **Un proche à distance, au téléphone.**


## Ce qu'il faut tester 

**1. Seul, PC + téléphone (d'abord le vieux Galaxy)**

### PC
- [x] Sur le PC, crée un coffre avec `kinlight_creator.html`, ajoute 2 ou 3 entrées, puis Save.
- [x] Envoie-toi le fichier par mail et ouvre-le sur PC, depuis la messagerie puis depuis Téléchargements.
- [x] Choisis « I've been invited », note les 6 mots et retape-les. Le message d'attente s'affiche-t-il ? Combien de temps dure-t-il ?
- [x]  **Touche « Copy the code » et colle-le dans un vrai message.** C'est le point le moins sûr : le presse-papiers était simulé dans mes tests.
- [x]  Ferme la page, rouvre le fichier et choisis « I already wrote down my passphrase » : tu dois retrouver le même code et les mêmes mots.
- [x]  Sur le PC, colle le code reçu, compare les mots, ajoute la personne, puis Save.
- [x]  Ouvre le nouveau fichier sur le téléphone avec les 6 mots.

### Mobile
- [x] Sur le PC, crée un coffre avec `kinlight_creator.html`, ajoute 2 ou 3 entrées, puis Save.
- [x] Envoie-toi le fichier par mail et ouvre-le sur le téléphone, depuis la messagerie puis depuis Téléchargements.
- [x] Choisis « I've been invited », note les 6 mots et retape-les. Le message d'attente s'affiche-t-il ? Combien de temps dure-t-il ?
- [x]  **Touche « Copy the code » et colle-le dans un vrai message.** C'est le point le moins sûr : le presse-papiers était simulé dans mes tests.
- [x]  Ferme la page, rouvre le fichier et choisis « I already wrote down my passphrase » : tu dois retrouver le même code et les mêmes mots.
- [x]  Sur le PC, colle le code reçu, compare les mots, ajoute la personne, puis Save.
- [x]  Ouvre le nouveau fichier sur le téléphone avec les 6 mots.



**2. Titulaire sur téléphone** : ajoute une personne et enregistre. Retrouves-tu facilement le nouveau fichier ?
- [x] C'est un peu la misère sur mobile mais bon ça fonctionne bien (S25 Ultra)
- [x] PC - Je créé un premier vault "vide" je l'envoie par mail
- [x] Mobile - J'ouvre le coffre en tant que owner
- [x] Mobile - Je crée une entrée
- [x] PC - J'envoie un code d'invitation
- [x] Mobile - J'ajoute la personne après avoir vérifié les 4 mots. Je lui donne le droit de voir l'unique fiche
- [x] Mobile - J'envoie la dernière version du coffre
- [x] PC - J'ouvre le coffre en tant que bénéficiaire et je vois l'entrée


**3. Avec de vraies personnes**, le plus important : ton conjoint ou un proche à côté de toi, puis quelqu'un à distance au téléphone. N'aide pas, et note :
- [x] le temps passé et les erreurs en recopiant les 6 mots ;
- [x] si la personne te lit les 6 mots au lieu des 4 ;
- [x] si elle essaie d'ouvrir le premier fichier avec sa phrase de passe ;
- [x] si toi, après Save, tu envoies bien le **nouveau** fichier.

**4. Plus tard** : Firefox, et Safari sur Mac. (iPhone et iPad : hors V1 depuis le 2026-12-20, la page le dit.)
 - [x] Voir modification car impossible d'ouvir simplement une PJ .html
 - [ ] Firefox 


## Quand passer en bêta?
Je propose ces critères, à toi de trancher :
- [x] les trois étapes ci-dessus réussissent sans ton aide ;
- [x] les fonctions manquantes sont faites ;
- [ ] Firefox et Safari sur Mac sont testés ;
- [ ] le guide utilisateur (#3) existe ;
- [ ] le format est prêt à être figé.

La bêta irait à des gens que tu n'accompagnes pas. Les vraies données attendraient `0.1.0` (la première release).