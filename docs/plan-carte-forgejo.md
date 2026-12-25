# Plan : carte Forgejo dans la console

**À valider par Dorian.** Forgejo héberge les projets Unreal sur le Mac mini. Son installation et sa sauvegarde sont décrites dans le dépôt UnrealHub (`docs/installer-forgejo.md`, `docs/sauvegarder-forgejo.md`).

Fin de l'étape : un coup d'œil au Tableau de bord dit si Forgejo tourne et si la dernière sauvegarde est bonne.

## Ce qui sera affiché

Un panneau **Forgejo** dans la colonne de droite du Tableau de bord, sous Stockage :

| Ligne | Exemple | En rouge si |
|---|---|---|
| État | Actif | arrêté ou en échec |
| Projets | 38 Go | jamais |
| Sauvegarde | il y a 9 h | ratée, ou aucune réussie depuis plus de 36 h |

- Une sauvegarde ratée montre sa raison, par exemple « Le disque est-il branché ? ».
- En cas de problème, la raison s'ajoute en haut du Tableau de bord, à côté du nom du serveur, comme « Disque presque plein ».
- Bouton **Redémarrer**, avec confirmation : « Les envois en cours seront coupés. » Grisé pendant une sauvegarde.
- Forgejo pas installé : aucun panneau, le Tableau de bord reste comme aujourd'hui.
- La place du disque de sauvegarde s'affiche déjà dans Stockage.

## Tâches

### F1. Agent
- **Contenu :** nouvelle demande `GET /api/forgejo`. L'agent y répond avec :
  - l'état du service, lu avec `systemctl`, la commande qui pilote les services ;
  - le résultat de la sauvegarde, lu dans `/var/lib/forgejo-sauvegarde/etat.json` ;
  - la taille de `/var/lib/forgejo`.
- **Taille :** mesurée dans un fil à part, une fois par heure au plus, et seulement si la console la demande. Le Mac mini est lent et sans ventilateur.
- **Dates :** l'agent envoie l'âge de la sauvegarde, pas sa date. Une horloge déréglée sur le PC ne fausse rien.
- **Compatibilité :** route ajoutée sans changer la version du protocole, comme celle du réseau. Un agent plus ancien répond 404 et le panneau n'apparaît pas.
- **Fichiers :** `proto/src/lib.rs`, `agent/src/forgejo.rs` (nouveau), `agent/src/main.rs`, `agent/src/backend/mock.rs`.
- **Test :** fichier absent, illisible ou incomplet ; sauvegarde réussie, ratée, jamais faite, trop vieille ; Forgejo absent.

### F2. Console
- **Contenu :** le panneau, les alertes et le bouton. Redémarrer passe par la commande de service qui existe déjà.
- **Fichiers :** `console/src/server.rs`, `console/src/tabs/dashboard.rs`, ou `console/src/tabs/forgejo.rs` si le panneau est long.
- **Test :** simulation des états (tout va bien, sauvegarde ratée, en retard, en cours, Forgejo arrêté) en fenêtre large et étroite ; relecture de l'interface par `gardien-da`.
- **Dépendances :** F1.

### F3. Essai réel et version
- **Contenu :** relecture, puis publication d'une version par Dorian : le Mac installe ses mises à jour depuis GitHub. Ensuite, sur le vrai serveur : débrancher le disque, lancer une sauvegarde et vérifier que la console passe au rouge, puis rebrancher.
- **Dépendances :** F2, Forgejo installé (T4) et sauvegardé (T5).

## Ordre

F1 et F2 peuvent se faire tout de suite : la simulation de l'agent remplace le serveur. F3 attend T4 et T5.

## Limite

La console ne prévient que lorsqu'elle est ouverte. Une alerte par e-mail ou sur le téléphone serait une autre étape.

## Hors du plan

Bouton « Sauvegarder maintenant », liste des copies, restauration depuis la console, liste des projets, mise à jour de Forgejo.

## À trancher par Dorian

- **Emplacement.** Proposition : le Tableau de bord, vu à chaque ouverture. L'autre choix, un onglet Forgejo, se justifierait avec plus de contenu.
