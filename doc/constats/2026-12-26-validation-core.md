# Constat : passe de validation d'oxydoras-core

| Date du constat | Commit relu | Répertoires vérifiés |
| --- | --- | --- |
| 2026-12-26 | [`bb1d2c8`](https://github.com/Korbier/oxydoras/commit/bb1d2c8ea39ea0008683412f50383266f49ae554) | `oxydoras-core/src/` en entier, `oxydoras-example/examples/002_triangle_core/` et `003_cubes/` |

`oxydoras-vulkan` a eu sa propre passe [le 24 décembre](2026-12-24-validation-toolkit.md) : seules les parties dont core se sert ont été relues ici. Les chemins partent de `oxydoras-core/src/`, sauf mention contraire. Les numéros de ligne correspondent au commit relu.

## Sommaire

- [En bref](#en-bref)
- [Ce qui est solide](#ce-qui-est-solide)
- [I1. Au loin, la profondeur confond deux surfaces](#i1-au-loin-la-profondeur-confond-deux-surfaces)
- [I2. Une frame très longue fait bondir la caméra](#i2-une-frame-très-longue-fait-bondir-la-caméra)
- [M1. Les messages d'erreur ne sont jamais affichés](#m1-les-messages-derreur-ne-sont-jamais-affichés)
- [M2. Trois situations empêchent le jeu de bien démarrer](#m2-trois-situations-empêchent-le-jeu-de-bien-démarrer)
- [M3. La mémoire d'une frame exceptionnelle n'est jamais rendue](#m3-la-mémoire-dune-frame-exceptionnelle-nest-jamais-rendue)
- [M4. Sans réglage, le jeu dessine sans limite](#m4-sans-réglage-le-jeu-dessine-sans-limite)
- [M5. Finitions](#m5-finitions)
- [Déjà connu, pas relevé](#déjà-connu-pas-relevé)
- [Ce qui a été vérifié, et ce qui ne l'a pas été](#ce-qui-a-été-vérifié-et-ce-qui-ne-la-pas-été)

## En bref

| Axe | Avis | Points relevés |
| --- | --- | --- |
| Sécurité | Un seul bloc `unsafe`, justifié. Aucune faute de mémoire trouvée, aucune dépendance avec une faille connue. Les défauts relevés touchent la robustesse au démarrage. | M2 |
| Performance | Le coût du moteur par frame est négligeable. Restent deux réglages à revoir. | M3, M4 |
| Qualité | Code court, documenté et testé. Deux comportements gêneront un vrai jeu, et les erreurs s'affichent mal. | I1, I2, M1, M5 |

Aucun point bloquant, 2 importants, 5 mineurs.

Ordre conseillé : I1 d'abord, car chaque nouveau pipeline rendra le changement plus long. Puis I2 et M1, courts. Le reste peut attendre.

## Ce qui est solide

- **Destruction.** Le rendu part avant la fenêtre, et `Presenter` attend le GPU avant de détruire quoi que ce soit, même après une erreur.
- **Synchronisation.** Les tests passent avec la validation de synchronisation. L'image de profondeur, partagée par toutes les frames, est bien protégée par sa barrière.
- **Arrêt sur erreur.** Après une erreur, plus rien n'est dessiné, et chaque état est quand même prévenu avec `on_exit`.
- **Entrées.** Un appui bref n'est pas perdu, et une touche tenue ne reste pas coincée quand la fenêtre perd le focus.
- **Données par frame.** Le compilateur empêche de garder un `FrameSlice` après sa frame, et d'envoyer un type avec des octets de remplissage.

| Mesuré en release, sur CPU | Durée |
| --- | --- |
| Entrées, états et vue de scène, par frame | 0,2 µs, 2 allocations |
| `FrameArena::push`, 1 000 matrices en un appel | 1,7 µs |
| `FrameArena::push`, 1 000 matrices en 1 000 appels | 4,8 µs |

À 60 images par seconde, une frame dure 16 700 µs : il n'y a rien à optimiser ici.

## Important

### I1. Au loin, la profondeur confond deux surfaces

**Important, à régler avant J4.** `scene/projection.rs:25`, `oxydoras-vulkan/src/toolkit/pipeline/mod.rs:122`. Calculé.

- **La règle.** La profondeur est un `f32`, et un `f32` est beaucoup plus précis près de 0 que près de 1. La perspective, elle, donne presque toutes ses valeurs à ce qui est tout près de la caméra. Aujourd'hui, le loin vaut 1 : les deux effets s'ajoutent, et il ne reste presque rien pour distinguer ce qui est loin.
- **Ce qui casse.** Deux surfaces proches l'une de l'autre se mélangent en scintillant (*z-fighting*).

| Distance à la caméra | Écart nécessaire aujourd'hui | Écart avec une profondeur inversée |
| --- | --- | --- |
| 10 m | 0,1 mm | moins de 0,01 mm |
| 100 m | 8 mm | moins de 0,01 mm |
| 500 m | 32 cm | 0,05 mm |
| 900 m | 62 cm | 0,1 mm |

Avec la projection par défaut, de 0,1 m à 1 000 m.

- **Correction proposée.** La profondeur inversée (*reversed-Z*) : 1 au plus près, 0 au plus loin. Les deux effets se compensent. C'est l'usage dans les moteurs actuels, et cela ne coûte rien au GPU. Trois endroits changent ensemble : la matrice de `Projection`, la comparaison du pipeline (`GREATER` au lieu de `LESS`) et la valeur d'effacement (0 au lieu de 1).
- **À savoir.** `Projection`, `Pipeline` et `VkRenderingAttachmentInfo::depth` doivent rester d'accord. C'est la raison de le faire maintenant : seuls l'exemple `003` et deux tests s'en servent.

### I2. Une frame très longue fait bondir la caméra

**Important.** `application/engine.rs:73`, `game_state/mod.rs`. Reproduit.

- **La règle.** Quand une frame dure trop longtemps, la simulation est plafonnée à 5 pas, soit 83 ms. Le jeu ralentit au lieu de sauter.
- **Ce qui casse.** `FrameContext::elapsed` n'a pas ce plafond. Si le chargement d'un niveau bloque 3 secondes pendant que le joueur avance, `FreeCameraController` déplace la caméra de 15 m d'un coup, à travers les murs, alors que la simulation n'a avancé que de 83 ms. Tout code du jeu qui se sert de `elapsed` a le même problème.
- **Correction proposée.** Plafonner `elapsed` dans `Engine`, avec la même limite que `FrameClock`, et le dire dans la documentation.

## Mineurs

### M1. Les messages d'erreur ne sont jamais affichés

**Mineur (qualité).** `error.rs`, `main` des exemples `002` et `003`. Reproduit.

- **La règle.** Quand `main` renvoie une erreur, Rust affiche sa forme `Debug`, pas son message.
- **Ce qui casse.** Sans les validation layers, l'exemple affiche `Error: Vulkan(Vulkan(VK_ERROR_LAYER_NOT_PRESENT))`. Les messages en français de `CoreError` et de `VkError` ne sont visibles nulle part. Et le message seul ne suffirait pas : pour une erreur du jeu, il dit « le code du jeu a échoué », la vraie cause étant dans `source`.
- **Correction proposée.** Une petite fonction de core qui écrit le message puis toutes ses causes, que les exemples appellent dans `main`.

### M2. Trois situations empêchent le jeu de bien démarrer

**Mineur (sécurité).**

- **Validation layers absentes.** `application/engine.rs:123`. Reproduit. `enable_debugging = true` sans le SDK Vulkan arrête le jeu. Or `load_or_create` écrit `true` dans le fichier quand le jeu est compilé sans `--release` : il suffit que ce fichier parte avec le jeu. Proposition : prévenir dans les journaux et continuer sans elles.
- **Fenêtre réduite dès l'ouverture.** `render/presenter.rs:64`. Reproduit sur `Presenter`, qui renvoie `SwapChainZeroExtent` à la création, alors que `draw` sait attendre. Windows peut ouvrir un programme réduit, par exemple depuis un raccourci réglé ainsi. L'essai sous Wine avec `start /min` n'a pas provoqué l'erreur : à confirmer sur un vrai Windows. Proposition : attendre que la fenêtre soit visible avant de créer le rendu.
- **Fenêtre immense.** `config/window_config.rs:27`. Reproduit sous Wine. `width = 100000` est accepté, et donne une image de 32 759 pixels, plus que les 16 384 permis par le pilote : les validation layers le signalent. Proposition : refuser plus de 16 384 dans `validate`.

### M3. La mémoire d'une frame exceptionnelle n'est jamais rendue

**Mineur (performance).** `render/frame_arena.rs:106`. Mesuré.

- **Ce qui casse.** `FrameArena` grandit seule, mais ne rétrécit jamais. Une frame en vol qui a envoyé 100 Mio une seule fois garde un buffer de 100 Mio pour toujours. Si le pic dure trois frames, les trois frames en vol du réglage par défaut en gardent 300.
- **Pas touché.** Un usage régulier : la taille se stabilise, ce qui est voulu.
- **Correction proposée.** Après une centaine de frames où moins d'un quart du buffer a servi, en recréer un plus petit.

### M4. Sans réglage, le jeu dessine sans limite

**Mineur (performance).** `config/renderer_config.rs:23`. Lu.

- **Ce qui coûte.** `enable_vsync` vaut `false` par défaut. Un jeu qui ne règle rien dessine donc autant d'images qu'il peut, même devant un menu : GPU à fond, bruit et batterie, pour des images que l'écran ne montre pas. Sur un GPU intégré, cela chauffe aussi le processeur.
- **Correction proposée.** `true` par défaut. Les deux exemples le demandent déjà. Pour mesurer les performances, on le coupe.

### M5. Finitions

**Mineur.** Lu, sauf mention contraire.

- **Erreurs perdues.** `application/mod.rs:73`, `game_state/game_state_manager.rs:66`. Quand deux choses échouent à la fermeture, seule la première erreur est renvoyée, et l'autre n'est écrite nulle part. Reproduit : « sauvegarde impossible » disparaît derrière « réseau coupé ». Un `error!` dans les journaux suffit.
- **Fichier de configuration à moitié écrit.** `config/mod.rs:67`. `save` écrit directement dans le fichier. Une coupure au mauvais moment laisse un fichier tronqué, refusé au prochain démarrage. L'usage : écrire à côté, puis renommer.
- **Remplacer un objet pendant le jeu.** `render/mod.rs:24`. La documentation de `Renderer` dit que le moteur attend le GPU à la fin. Elle ne dit pas qu'un buffer remplacé en cours de jeu, lui, est peut-être encore lu par le GPU. Une phrase, en attendant la destruction différée de J4.
- **Nom du programme.** `application/engine.rs:119`. Vulkan reçoit toujours `oxydoras` comme nom de jeu. Le titre de la fenêtre conviendrait mieux.

## Déjà connu, pas relevé

- **Destruction différée, géométrie partagée.** Prévues en J4.
- **Sommets lus dans la mémoire du CPU.** Les exemples le signalent. Le streaming, en J8, enverra les meshes dans la mémoire du GPU.
- **`SceneView` recréée à chaque frame.** Sans importance avec des caméras seules. À réutiliser quand elle contiendra des milliers d'objets, en J3.
- **CI désactivée.** Quota GitHub épuisé : les vérifications sont lancées à la main.
- **`ttf-parser` n'est plus maintenu.** Il vient de `winit`, sous Linux seulement.

## Ce qui a été vérifié, et ce qui ne l'a pas été

- **Exécuté :** les tests de core en debug avec la validation de synchronisation, puis en release, `cargo audit` (191 dépendances, aucune faille connue), et clippy avec ses conseils les plus stricts, sans rien d'utile de plus. Les tests du workspace, clippy pour Linux et Windows et `cargo doc` venaient de passer sur le même code.
- **Reproduit ou mesuré** avec des programmes à part, sur lavapipe ou sous Wine : I1 (calcul sur CPU), I2, M1, M2, M3 et le premier point de M5.
- **Lu seulement :** M4 et le reste de M5. Pour le remplacement d'un buffer encore utilisé, un essai n'a provoqué aucun message.
- **Pas testé :** un vrai Windows et un vrai GPU. Les durées ne concernent que le travail du CPU.
