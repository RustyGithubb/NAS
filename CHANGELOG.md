# Changelog

## 0.2.3 — 2026-12-30
### Ajouts
- Tableau de bord : nouveau panneau Forgejo qui montre l'état du service, la place qu'il prend, la date de la dernière sauvegarde, et permet de le redémarrer.
- Nouveau logo de la console : un cerveau vu de dessus sur fond noir. Il apparaît dans la fenêtre, dans l'icône du programme (Windows et Linux) et dans la barre latérale, où il tourne toujours au clic.
### Modifications
- Fichiers : la croix de fermeture des onglets est plus lisible.
- Sous Windows, le réglage de flou propre à Linux est ignoré, pour éviter un effet inutile.
- Compatibilité avec la version récente de Rust (1.101) : corrections de compilation et de mise en forme, sans changement visible pour l'utilisateur.

## 0.2.2 — 2026-12-21
### Ajouts
- Réglages › Apparence : nouveau réglage « Matière » pour le fond de la fenêtre. Opaque (couleur pleine), Transparent (couleur qui laisse voir le bureau), Verre (fond flouté du bureau, sous Linux comme sous Windows 11) et Aquarelle (fond d'écran flouté). Si le verre n'est pas disponible sur le PC, la fenêtre reste une couleur translucide.
- Matière : teinte au choix posée sur le fond (bouton « Par défaut » pour revenir à celle du thème), et réglage de l'opacité, du flou et des couleurs selon la matière choisie.
- Matière : option « Suivre la matière Entraille » pour reprendre la matière, l'opacité, le flou et les couleurs du thème Entraille ; la teinte reste celle de l'app.
- La matière s'applique aussi aux onglets détachés et à la fenêtre Fichiers.
- Réglages › Apparence : le style de fenêtre (Windows ou macOS Custom) se choisit désormais par tuiles avec un aperçu, comme le choix du thème.
### Modifications
- « Fusionner avec le système » devient un interrupteur encadré, plus lisible que la simple case à cocher.
- Les cartes et les panneaux gardent leur propre couleur ; seul le fond de la fenêtre suit la matière choisie.

## 0.2.1 — 2026-12-19
### Ajouts
- Console pour Linux (testée sur Rocky 10) : archive `nas-console-x86_64-unknown-linux-gnu.tar.xz` avec `install-linux.sh` (console dans `~/.local/bin`, lanceur « NAS » dans le menu des applications). Clé d'accès gardée dans le coffre du bureau (KWallet, GNOME Keyring), une seule fenêtre à la fois, mise à jour automatique depuis Réglages comme sous Windows. « Ce PC » montre « / » et les disques branchés.
- Réglages › Apparence : « Fusionner avec le système » (cadre, coins arrondis et boutons de fenêtre du système) et style de fenêtre Windows ou macOS Custom (pastilles de couleur, coins arrondis), comme dans WorkTable. Les fenêtres de l'explorateur suivent.
### Modifications
- Fichiers : « Envoyer des fichiers… » et le choix du dossier de téléchargement existent aussi sous Linux.
- Limite : sous Linux, glisser des fichiers de la console vers le bureau ou le gestionnaire de fichiers n'est pas possible (Windows seulement).

## 0.2.0 — 2026-11-26
### Ajouts
- Synchro : les comptes peuvent se connecter « via Google ». À la création (Synchro › Nouveau compte), on choisit Classique ou Via Google et on indique l'adresse Google. L'app se connecte avec Google sans code d'invitation ; le mot de passe de chiffrement reste demandé, le serveur ne lit jamais les données. L'adresse Google s'affiche dans la fiche du compte.
- Synchro › Réglages : « Connexion Google », avec l'identifiant client Google de chaque app. Une app absente de la liste ne peut pas se connecter avec Google ; liste vide = aucune.
- Synchro : un PC qui se reconnecte reprend son poste au lieu d'apparaître comme un nouveau poste.
- Guide `docs/synchro-google-et-reconnexion.md` pour les apps (connexion Google, reconnexion, restauration complète des données).
### Modifications
- Synchro : la déconnexion depuis une app garde le poste, affiché « déconnecté » ; la révocation l'efface.
- Synchro : réinitialiser un compte oublie aussi son compte Google lié (l'adresse reste).
- Agent : vérifie les connexions Google avec les clés publiques de Google, téléchargées puis gardées 6 h. Le serveur doit donc pouvoir joindre googleapis.com.
- `sync-client` (pour les apps) : connexion Google, identifiant de poste, restauration complète des données après reconnexion.
- Compatibilité : les anciennes apps et les anciennes consoles continuent de fonctionner ; la base de l'agent reçoit ses nouvelles colonnes au démarrage. Pour la connexion Google, mettre à jour l'agent avec la console 0.2.0 (sinon pas de connexion Google).

## 0.1.1 — 2026-11-23
### Modifications
- Réglages : ce n'est plus un onglet mais un panneau sur fond flouté, comme le panneau Compte, ouvert et fermé par la pilule ⚙️ (Échap ou un clic à côté le ferment). Les réglages sont en sections séparées par des filets ; le panneau laisse le même écart à gauche et à droite (16 % de la fenêtre).

## 0.1.0 — 2026-11-18
### Ajouts
- Première version publiée : la console Windows s'installe avec un installeur (icône du logo), et l'agent Linux est construit par GitHub à chaque version publiée.
- Console : mise à jour automatique depuis Réglages › Général (vérifier, installer, redémarrer) ; une pastille sur Réglages signale une nouvelle version.
- Console : une seule fenêtre à la fois ; relancer la console ramène la fenêtre déjà ouverte au premier plan. Après une mise à jour, la nouvelle version attend que l'ancienne se ferme.
- Compte : le panneau disparaît en fondu inversé, comme il apparaît.
- Console : pastille Compte ronde en haut à gauche (initiales du nom déclaré par l'agent, pastille d'état de la liaison). Un clic ouvre le panneau Compte, sur fond flouté comme dans WorkTable.
- Compte : l'adresse de l'agent et la clé d'accès y sont désormais, dans des champs protégés (Éditer / Valider / Annuler). L'état de la liaison et les mises à jour de l'agent aussi.
- Synchro : image de profil des comptes (envoyée par l'app) dans un encadré en haut du panneau du compte et en petit devant chaque compte de la liste ; initiales sans image.
- Synchro (nouvel onglet, icône ↻) : synchronisation des apps avec le serveur. Répertoire d'apps (WorkTable inscrite d'office, « Inscrire une app » avec icône, quota, historique, version minimale ; couper / supprimer), comptes (création avec code d'invitation valable 48 h, apps autorisées et quota par app, postes connectés et « Révoquer », réinitialisation, suppression), vue d'ensemble (espace, postes, activité récente, alertes en rouge, sauvegarde, adresse publique, interrupteur général). Protocole v10 : mettre à jour l'agent et la console ensemble.
- `crates/sync-client` : client de synchronisation commun aux apps (WorkTable d'abord) : premier login avec le code d'invitation et code de récupération, connexion, envoi / réception, changement de mot de passe. Chiffrement de bout en bout sur le poste (Argon2id, AES-256-GCM, noms en HMAC-SHA256, une clé par app).
- Agent : module de synchronisation (`/sync/…` pour les apps, avec leurs propres sessions ; `/api/sync/…` pour la console). Base SQLite dans `/srv/nas/sync`, contenu chiffré par les apps (le serveur ne voit ni les noms ni le contenu), versions gardées selon l'historique de l'app, sauvegarde nocturne dans `/srv/nas/sauvegardes/sync`. Les demandes `/api/…` arrivées par Caddy (`X-Forwarded-For`) sont refusées.
- Tableau de bord : panneau Réseau (Wi-Fi, signal, bande et canal, liaison, point d'accès, IP, passerelle, DNS, débit reçu/envoyé en direct sur 5 min, latence et pertes vers la box et internet, coupures Wi-Fi et leur raison, bouton « Tester le débit »), en rouge si signal faible, pertes ou coupure récente. Le stockage passe à droite. Nécessite la mise à jour de l'agent (sinon « Agent trop ancien »).
- Doc `heberger-un-site.md` : mise en place réelle du serveur web (Caddy sans page par défaut, Caddy dans le groupe `www-data`, limites PHP, base WordPress, accès en IPv6 car l'IPv4 de la Bbox est partagée, enregistrements AAAA, bloc Caddy de la synchro, pare-feu `ufw`).
- Fichiers : disques connectés listés sous « Ce PC » dans le volet de gauche (nom Windows du disque, clé USB, lecteur réseau…), comme dans l'Explorateur.
- Fichiers : vignettes des images en vue « Grandes icônes » et dans la Galerie, à la place de l'icône.
- Fichiers : un onglet tiré par son intitulé hors de la barre d'onglets s'ouvre seul dans sa fenêtre (barre de titre maison, épingle « toujours au premier plan ») ; la fermer le ramène dans l'explorateur. Chaque fenêtre affiche son propre dossier ; copier/coller marche d'une fenêtre à l'autre.
- Fichiers : aperçu du fichier sélectionné dans le volet Détails à la place de l'icône (images png, jpg, gif, webp, bmp jusqu'à 25 Mo ; début des fichiers texte et de code, 64 Ko).
- Synchro : image de profil d'un compte. Les apps l'envoient en clair (`PUT /sync/avatar`, PNG de 64 Ko au plus), à part des fichiers chiffrés ; la console la lit avec `GET /api/sync/users/{id}/avatar`. `sync-client` : `set_avatar` / `clear_avatar`.
### Corrections
- Synchro : la sauvegarde nocturne retire les versions purgées du serveur (elle les gardait pour toujours) ; une version purgée reste dans la sauvegarde tant qu'une des copies de la base gardées peut encore la citer.
- Console : un trou de réseau de moins de 15 s ne fait plus passer l'agent « hors ligne » (l'état précédent reste affiché et la console réessaie).
- Fichiers : volet de gauche réorganisé, groupe « NAS » avec Accueil, Galerie (dossier Médias), Fichiers (dossier Partage) et Sauvegardes.
- Agent : les départs volontaires du Mac (reconnexion, réglage Wi-Fi changé) ne comptent plus comme des coupures dans le panneau Réseau.
- Console : un agent d'une autre version du protocole n'est plus traité comme hors ligne ; Réglages › Serveur garde le bouton « Rechercher » pour le mettre à jour, et les onglets expliquent quoi faire.
- Fichiers : plus d'espace autour des séparateurs du volet de gauche ; boutons couper / copier / coller / renommer / supprimer retirés de la barre du haut (toujours au clic droit et au clavier).
- Fichiers : glisser un élément d'un dossier du serveur à un autre le déplace (Ctrl : copie) au lieu de le dupliquer.
- Fichiers : volet de navigation plus serré (lignes plus basses, sans espace entre elles).
- Fichiers (Windows) : glisser des éléments hors de la console les dépose dans l'Explorateur ou sur le Bureau. Ceux du serveur sont téléchargés dès que le pointeur sort de la fenêtre (visibles dans Transferts) ; l'Explorateur les copie une fois le téléchargement fini.
- Fichiers : « Ce PC » dans le volet de gauche (dossiers personnels et disques de cet ordinateur : ouvrir, renommer, nouveau dossier, corbeille de Windows, épingler). Glisser-déposer d'un dossier à un autre (liste, autre onglet — survolé, il passe au premier plan —, volet de gauche) : serveur → PC = téléchargement, PC → serveur = envoi, serveur → serveur ou PC → PC = copie (Maj : déplacement) ; dossiers compris. Copier/coller marche aussi entre le serveur et ce PC. « Télécharger… » demande le dossier de destination. Onglet Transferts : progression, vitesse, temps restant, ✓ ou ✗, Ouvrir / Afficher dans le dossier / Afficher sur le serveur, « Effacer les terminés ».
- Fichiers : bouton ⧉ pour détacher l'explorateur dans sa propre fenêtre (même barre de titre, épingle « toujours au premier plan », position et taille retenues) ; fermer la fenêtre le ramène dans la console.
- Fichiers façon Explorateur Windows : onglets (Ctrl+T / Ctrl+W, clic du milieu), barre d'adresse avec recherche dans le dossier, barre de commandes (Nouveau, couper, copier, coller, renommer, supprimer, Trier, Afficher, Détails), volet Accueil / Galerie / épinglés / emplacements, page Accueil (accès rapide, fichiers récents), page Galerie, volet Détails ; menus clic droit sans raccourcis. Protocole v9.
- Journaux : vue « Tout le système » par défaut, comme `journalctl -f` dans un terminal (invite, heure, machine, programme en couleur, erreurs en rouge, avertissements en jaune) ; services à surveiller toujours visibles, tous les services dans un menu dépliable. Protocole v8.
- Mise à jour automatique de l'agent depuis GitHub (chaque nuit, seulement si la CI est verte, retour à l'ancienne version si la nouvelle ne démarre pas) et bouton « Rechercher » dans Réglages › Serveur. Protocole v7.
- `deploy/` : services systemd (démarrage de l'agent, mise à jour nocturne, rallumage du Mac mini après une coupure de courant) et `install.sh`.
- Problèmes en rouge partout : services en échec ou arrêtés alors qu'ils démarrent avec le système (filtre « Problèmes »), tuiles et jauges du tableau de bord au-delà de 90 % (ou 85 °C), sites coupés, erreurs. Les tâches ponctuelles arrêtées restent grises. Protocole v6.
- Tableau de bord : espace disque comme `df` sous Linux (utilisé sans la réserve de l'administrateur, et espace disponible). Protocole v5 : mettre à jour l'agent et la console ensemble.
- Squelette du projet : console (Windows), agent (serveur) et données partagées.
- Console : fenêtre sans cadre, barre latérale flottante (Tableau de bord, Services, Journaux, Fichiers, Réglages), 12 thèmes, français / anglais.
- Agent : envoie l'état de la machine (processeur, mémoire, disques, température, durée de fonctionnement).
- Tableau de bord : affiche cet état en direct ; adresse de l'agent dans Réglages › Serveur.
- Services : liste avec recherche et filtres, démarrer / arrêter / redémarrer (simulés hors du serveur).
- Journaux : lignes d'un service en direct, filtre, couleurs selon la gravité.
- Clé d'accès : l'agent refuse toute demande sans sa clé ; la console la garde dans le coffre de mots de passe de Windows (Réglages › Serveur).
- Repris de WorkTable : réglages des animations (vitesse, opacité, courbe, aperçu), police et taille par groupe de textes (titres, interface, texte, code), roue du logo qui fait trembler les cartes ; Réglages organisés comme WorkTable.
- Sites : sites web hébergés (WordPress, pages fixes) — en ligne / maintenance / coupé, certificat HTTPS, dossier des médias, sauvegarde immédiate (simulés hors du serveur).
- Onglets uniformisés comme WorkTable : même en-tête (sur-titre, titre, info), panneaux pleine hauteur, colonne de gauche de 260 px ; Services en trois colonnes (filtres, liste, détail), Journaux et Sites en liste + détail.
- Éléments en échec sur fond teinté d'accent (avec liseré), éléments arrêtés ou coupés « creusés » (fond sombre, contour, texte estompé).
- Journaux façon Terminal Windows (couleurs « Campbell ») : barre d'onglets avec le service ouvert, terminal qui occupe tout le panneau, curseur clignotant.
- Tableau de bord sur une seule grille : même écart entre tuiles, entre tuiles et panneaux, et entre panneaux ; panneaux alignés sur les tuiles.
- Tableau de bord : processeur sur toute la largeur (cœurs en grille équilibrée), stockage en dessous avec l'espace libre ; jauges sur toute la largeur disponible.
- Fichiers : explorateur des emplacements du serveur (Médias, Partage, Sauvegardes) en liste ou en galerie avec des émojis par type ; précédent / suivant / parent, fil d'Ariane, tri par colonne, sélection multiple (Ctrl, Maj), renommer (F2), nouveau dossier, copier / couper / coller, corbeille, favoris, menu clic droit, raccourcis clavier.
- Fichiers : recherche instantanée dans tout le serveur façon Everything (`*.png`, `ext:jpg;png`, `dossier:`), index tenu par l'agent.
- Fichiers : envoi par glisser-déposer ou bouton « Envoyer… », téléchargement dans Téléchargements\NAS (double-clic = télécharger et ouvrir).
### Changements
- Agent : le Mac mini ne compile plus l'agent. La mise à jour nocturne télécharge la version publiée par GitHub, vérifie son empreinte (SHA-256) et garde l'ancienne version si la nouvelle ne démarre pas.
- Serveur : l'installation n'a plus besoin de git (curl, tar et xz-utils à la place).
- Réglages ne gardent que Général, Apparence, Polices, Animations et À propos ; l'adresse de l'agent et la clé d'accès passent dans le panneau Compte.
- Textes d'aide mis à jour : ils renvoient vers « Compte › Clé d'accès » et « Compte › Agent » (pour mettre l'agent à jour : « Compte › Agent › Rechercher »).
