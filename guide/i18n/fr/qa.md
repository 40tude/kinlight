---
title: Questions et réponses
last_modified_date: 2026-12-29 10:48:13
translated_from: 2026-12-29 01:06:01
---

# Questions et réponses

<img class="art" src="../../images/art/questions.svg" alt="">

<div class="choices">
<a href="#owner"><b>Titulaire</b>J'ai un coffre</a>
<a href="#beneficiary"><b>Bénéficiaire</b>On m'a envoyé un fichier</a>
</div>

## Titulaire
{: #owner}

<details markdown="1">
<summary>Comment garder mon coffre en bon état et classer mes fiches ?</summary>

Voyez les [bonnes pratiques du titulaire](../../good_practices.html#owner) : relisez votre coffre, gardez vos 6 mots et
une copie de votre fichier, [classez vos fiches avec leurs titres](../../good_practices.html#titles) puisqu'il n'y a pas
de catégories.

</details>

<details markdown="1">
<summary>J'ai un fichier JSON (ou d'un autre format), pas un fichier CSV. Que faire ?</summary>

Kinlight n'importe qu'un seul format : le **CSV en UTF-8**. Il ne lit ni le JSON, ni les fichiers Excel, ni aucun autre
format. Voyez [Préparez votre fichier CSV](../../prepare_csv.html).

- **Le mieux : exportez de nouveau, au format CSV.** Si le fichier vient d'un gestionnaire de mots de passe, retournez-y
  et choisissez **CSV**. Un export CSV peut laisser des choses de côté (Bitwarden laisse les cartes et les identités) :
  ajoutez-les à la main.
- **Pas d'export CSV ? Utilisez un tableur sur votre ordinateur**, puis enregistrez au format **CSV UTF-8**. Cela
  fonctionne, mais c'est minutieux. Dans Excel pour Windows : **Données**, **Obtenir des données**,
  **À partir d'un fichier**, **À partir de JSON**.

  <figure class="shot wide"><img src="../../images/manual/open_json.png" alt="Le menu d'Excel : Obtenir des données, À partir d'un fichier, puis À partir de JSON"><figcaption>Excel : où trouver À partir de JSON</figcaption></figure>

  Une seconde fenêtre s'ouvre, où vous transformez la liste en tableau, puis développez les colonnes une par une.
  LibreOffice Calc (gratuit) peut aussi essayer d'ouvrir un fichier JSON. Vérifiez les titres et quelques mots de passe
  avant d'importer.
- **Seulement quelques fiches ?** Appuyez sur **Ajouter une fiche** et tapez-les.

**N'utilisez jamais un convertisseur en ligne.** Votre fichier contient vos mots de passe en clair. Le site peut être un
piège, fait pour les récolter.

Quand vous avez terminé, supprimez le fichier JSON, le fichier CSV et tout classeur enregistré, puis videz la corbeille.

</details>

<details markdown="1">
<summary>Comment ce fichier s'ouvrira-t-il dans 20 ans ?</summary>

<a id="twenty-years"></a>

Très probablement comme aujourd'hui : dans un navigateur web. Personne ne peut le promettre, c'est pourquoi Kinlight
n'en dépend pas. Le format du fichier est
[publié](https://github.com/40tude/kinlight/blob/main/docs/FORMAT-v1.md), et deux programmes qui le lisent, écrits dans
deux langages ([JavaScript](https://github.com/40tude/kinlight/tree/main/test-vectors/v1/js) et
[Rust](https://github.com/40tude/kinlight/tree/main/test-vectors/v1/rust)), sont publics. Un développeur peut les
utiliser, ou en écrire un nouveau. Il lui faudra toujours 6 mots.

Si vous le souhaitez, gardez une copie du projet Kinlight à côté de votre fichier :
[ce fichier ZIP sur GitHub](https://github.com/40tude/kinlight/archive/refs/heads/main.zip) contient le format et les
deux programmes, et aucun de vos secrets.

**La vraie question est : vos 6 mots seront-ils encore là dans 20 ans ?** Un fichier pourra être lu de nouveau plus
tard. Des mots perdus ne seront jamais retrouvés, par personne.

[Gardez-les sur papier](../../good_practices.html#words), et vérifiez ce papier chaque fois que vous
[relisez votre coffre, tous les 6 mois](../../good_practices.html#review).

</details>

<details markdown="1">
<summary>Puis-je appeler la personne à son hôtel pour comparer les mots de contrôle ?</summary>

**NON. Surtout pas.** N'appelez qu'un numéro que vous aviez déjà, comme son téléphone portable.

Dans toute la chaîne, le maillon le plus faible n'est pas le chiffrement. C'est l'être humain.

Exemple : vous recevez un message : « C'est Bob. Mon téléphone est cassé, appelle-moi à mon hôtel, voici le numéro. Et
voici mon code. » Vous appelez. Vous entendez la voix de Bob, aimable et pressée. Ce n'est pas Bob : une IA imite sa
voix. Les 4 mots correspondent, car ce sont les mots du code du voleur. Vous venez de donner à une personne inconnue
tout ce que vous aviez choisi pour Bob.

**Le plus sûr : faites-le ensemble, dans la même pièce**, et appuyez sur « Nous sommes dans la même pièce ». Regardez
ailleurs pendant que la personne note ses 6 mots.

Impossible de la joindre ou de la voir ? Attendez. Rien n'est perdu.

</details>

<details markdown="1">
<summary>Ma famille peut-elle l'ouvrir seulement après ma mort ?</summary>

Pas de lui-même. Un fichier qui fonctionne sans connexion ne peut pas savoir que vous avez disparu, et il suffit de
changer l'heure de l'ordinateur pour tromper une date écrite dans le fichier.

Vous pouvez vous en approcher, avec un notaire. Par exemple, pour Bob :

1. Invitez Bob comme d'habitude. Vérifiez son identité, ajoutez Bob au coffre et enregistrez le fichier.
2. **N'envoyez pas ce nouveau fichier à Bob.** Confiez-le à votre notaire, sur une clé USB.
3. Dites à Bob de garder ses 6 mots, et où se trouve le fichier.

En attendant, Bob a ses mots, mais aucun fichier qu'ils ouvrent. Le notaire a le fichier, mais pas les mots.

Connaissez les limites :

- **Toute copie enregistrée après l'ajout de Bob s'ouvre avec ses mots.** Si vous envoyez un fichier plus récent à une
  autre personne, Bob pourrait l'obtenir d'elle.
- Après chaque changement important, remplacez le fichier chez le notaire.
- Bob ne peut pas vérifier à l'avance que cela fonctionne.
- Si le fichier déposé est perdu et qu'il n'existe aucune autre copie, tout est perdu. Le laisser à deux endroits
  réduit le risque.
- Ce n'est pas une preuve de décès : tout dépend de la personne qui garde le fichier.

</details>

## Bénéficiaire
{: #beneficiary}

<details markdown="1">
<summary>J'ai reçu un coffre. Que faire pour être prêt le jour venu ?</summary>

Voyez les [bonnes pratiques du bénéficiaire](../../good_practices.html#beneficiary).

</details>

<details markdown="1">
<summary>J'ai perdu le fichier, mais j'ai encore mes 6 mots. Que faire ?</summary>

Cherchez-le d'abord : vos messages, vos téléchargements, une clé USB. Son nom commence par `kinlight_vault_`, suivi du
nom du titulaire.

Si le titulaire est en vie, demandez-lui de vous envoyer son dernier fichier. Vos 6 mots l'ouvrent. Vous n'avez pas
besoin d'une nouvelle invitation.

</details>

<details markdown="1">
<summary>J'ai perdu le fichier, et le titulaire est mort. Que faire ?</summary>

Vos 6 mots ouvrent toute copie enregistrée après que le titulaire vous a ajouté.

- Demandez à la famille et aux amis proches du titulaire. Leur fichier est le même que le vôtre : vos 6 mots l'ouvrent.
- Cherchez une clé USB ou un mot écrit dans les affaires du titulaire, et demandez au notaire.
- Si vous trouvez plusieurs fichiers, prenez celui dont le nom porte la date la plus récente.

Ne demandez que le fichier. Ne donnez jamais vos 6 mots à personne.

S'il n'existe aucune copie, le contenu est perdu. Personne ne peut le reconstituer, pas même Kinlight.

</details>

## Un problème

<details markdown="1">
<summary>Mon coffre s'est verrouillé ou masqué tout seul. Pourquoi ?</summary>

Après **5 minutes** sans un clic, une touche ou un contact du doigt dans Kinlight, il protège ce qui est à l'écran.

- **Rien à enregistrer :** le coffre se verrouille. Tapez vos 6 mots pour le rouvrir.
- **Modifications non enregistrées** (titulaire) : le coffre est seulement masqué. Tapez vos 6 mots : vous retrouvez
  tout comme vous l'aviez laissé. Rien n'est encore enregistré : appuyez donc sur **Enregistrer**.
- **Pendant que vous notiez de nouveaux mots :** ils sont effacés. Jetez ce papier, de nouveaux mots seront tirés au
  sort.

Travailler dans un autre onglet ou une autre fenêtre revient à ne rien faire dans Kinlight.

</details>

<details markdown="1">
<summary>Quelque chose ne fonctionne pas. À qui le dire ?</summary>

Écrivez à kinlight.help@gmail.com, ou [ouvrez un ticket sur GitHub](https://github.com/40tude/kinlight/issues) (« issue »). Un ticket
est public et demande un compte GitHub.

Dites ce que vous faisiez, ce que vous avez vu, votre appareil, et la version affichée sous le premier écran.

**N'envoyez jamais votre coffre ni vos 6 mots.** Vérifiez vos captures d'écran avant de les envoyer.

</details>

## iPhone et iPad

<details markdown="1">
<summary>Puis-je ouvrir un coffre sur un iPhone ou un iPad ?</summary>

<a id="iphone"></a>

Sur un iPhone ou un iPad, Apple n'affiche qu'un aperçu du fichier : rien n'y fonctionne.

Si vous n'avez rien d'autre, il existe un détour avec **Raccourcis**, une application d'Apple. Servez-vous-en pour
**lire** un coffre. Enregistrer des modifications de cette façon n'a pas été essayé. Les noms ci-dessous peuvent varier
selon votre version d'iOS.

D'abord, téléchargez le fichier : touchez-le, puis **Partager**, puis **Enregistrer dans Fichiers**.

Ensuite, une seule fois, créez dans **Raccourcis** un nouveau raccourci avec ces 4 actions, dans cet ordre :

1. **Sélectionner un fichier**, puis choisissez le fichier que vous venez d'enregistrer.
2. **Encoder en base64**. Réglez **Sauts de ligne** sur **Aucun**.
3. **Texte**. Tapez `data:text/html;base64,` puis ajoutez juste après, sans espace, la variable **Encodé en base64**.
4. **Ouvrir les URL**, avec ce texte.

Pour lire votre coffre, lancez le raccourci et choisissez le fichier. Il s'ouvre dans Safari.

</details>
