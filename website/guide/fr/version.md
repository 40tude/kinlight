---
title: Existe-t-il une version plus récente ?
last_modified_date: 2026-12-29 15:51:20
translated_from: 2026-12-29 15:51:20
---

# Existe-t-il une version plus récente de Kinlight ?

**Kinlight est le programme. Votre coffre est ce que vous mettez dedans.** Cette page parle du programme. Elle ne peut
pas dire si vous avez le dernier fichier du titulaire.

<p id="yours" class="promise" hidden>Votre Kinlight : <b></b></p>

## On m'a envoyé le fichier

**Vous n'avez rien à faire.** Si vous avez une question, demandez au titulaire du coffre.

## C'est mon coffre

1. Ouvrez la [dernière version](https://github.com/40tude/kinlight/releases/latest). Son numéro est dans le titre.
2. Comparez-le avec votre numéro, affiché au bas du premier écran de votre fichier. Même numéro : arrêtez-vous ici.
3. S'il est différent, téléchargez-y `kinlight_creator.html` et ouvrez-le.
4. Appuyez sur **Mettre à jour un coffre que j'ai déjà** et choisissez votre dernier fichier.
5. Envoyez le nouveau fichier à vos bénéficiaires.

<div class="warning" markdown="1">

Kinlight ne vous envoie jamais de mise à jour. Si un message vous apporte une « nouvelle version », ne l'ouvrez pas, et
n'y tapez jamais vos 6 mots.

</div>

<script>
  // The number comes from the address: show it only if it looks like a version, and as text.
  const version = new URLSearchParams(location.search).get("v") || "";
  if (/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(version) && version.length <= 40) {
    document.querySelector("#yours b").textContent = version;
    document.querySelector("#yours").hidden = false;
  }
</script>
