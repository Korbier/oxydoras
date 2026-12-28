# 4. Comment ça marche

[Sommaire](README.md) · Précédent : [Utiliser le crate](03-utiliser-le-crate.md)

## Du texte au haut-parleur

```mermaid
flowchart LR
    file["fichier<br/>.strudel"] -- "language, mini" --> song["Song<br/>pistes et motifs"]
    song -- "Sequencer::advance" --> notes["notes<br/>100 ms en avance"]
    notes -- "file sans verrou" --> engine["Engine::fill<br/>synth"]
    engine --> card["carte son"]
    params["paramètres"] -. "lus au départ de chaque note" .-> song
    mutes["pistes coupées"] -. "tout de suite" .-> engine
```

## Les modules

| Module | Contenu |
| --- | --- |
| `fraction` | Le temps, en fractions exactes |
| `pattern` | `Pattern`, la fonction du temps, et tout ce qui la transforme |
| `mini` | La mini-notation, qui transforme `"bd [sd sd]"` en motif |
| `language` | Le reste du langage : pistes, constantes, fonctions. Privé, on y accède par `Song` |
| `note` | `Note`, une note et ses réglages, et `Control`, le nom de chaque réglage |
| `param` | `Param`, une valeur que le jeu change |
| `song` | `Song` et `Track` |
| `synth` | Le calcul du son : oscillateurs, enveloppe, filtres, batterie, effets, mélange |
| `live` | Le calcul au fur et à mesure : `Controls`, `Sequencer`, `Engine` |
| `error`, `wav` | Les fautes et leur place, et l'écriture d'un fichier |

## Les motifs

**Un motif est une fonction du temps**, comme un shader est une fonction de la position. On lui demande « que se passe-t-il entre 0 et 1/4 ? », et il répond par une liste d'événements. Il ne garde aucun état : on peut poser deux fois la question, ou sauter au milieu du morceau. `fast(2)` ne recopie rien : il interroge le motif d'origine avec un temps deux fois plus rapide.

**Les temps sont des fractions exactes.** Un tiers de cycle n'existe pas en `f32`, et l'erreur se cumulerait jusqu'à décaler deux pistes.

**Le hasard est une fonction du temps lui aussi**, comme le bruit d'un shader. Le même passage donne toujours le même tirage.

## Les threads

La carte son appelle notre code toutes les quelques millisecondes, dans son propre thread. En retard, on entend un craquement. Dans ce thread, donc : ni allocation, ni `Mutex`, ni lecture de fichier, ni message.

- **Les notes** passent par une file sans verrou, qui en contient 2048. Une `Note` n'a aucun pointeur : la recopier ne coûte presque rien, et le thread audio n'a rien à libérer.
- **Couper une piste** ne passe pas par la file : le thread audio lit une case par piste. C'est donc presque immédiat, et le volume descend en 10 ms, car un arrêt net s'entend comme un clic.
- **Une piste coupée** est toujours calculée, en silence. Elle revient ainsi aussitôt, à sa place dans le morceau.
- **Un paramètre** est lu quand le séquenceur prépare la note. Il s'entend donc avec un retard d'environ 100 ms : bien pour une ambiance, trop pour un bruitage.
- **Après un long blocage**, les notes en retard sont sautées, au lieu de partir toutes à la fois.

Ce crate ne crée aucun de ces threads. C'est le travail de [`core::audio`](../oxydoras-core/12-audio.md#comment-ça-marche).

## Le calcul du son

Une `Voice` joue une note, échantillon par échantillon. Le `Mixer` additionne les voix par orbite, applique les effets de chaque orbite, puis additionne les orbites.

| Étape | Méthode |
| --- | --- |
| **Les ondes** | Calculées naïvement, une onde carrée ou en dents de scie crée de fausses notes : c'est l'aliasing, comme en rendu. La correction s'appelle PolyBLEP, et arrondit chaque saut |
| **La batterie** | Deux ingrédients : une « peau », un sinus dont la hauteur chute très vite, et un « souffle », du bruit sans ses graves |
| **Les filtres** | Un filtre à variables d'état, stable même quand sa fréquence bouge. `24db` en met deux à la suite |
| **La saturation** | Une tangente hyperbolique, qui arrondit les pics au lieu de les couper |
| **L'écho** | Un tableau circulaire de 2 secondes |
| **La réverbération** | Huit échos de longueurs différentes, qui se mélangent entre eux à chaque passage (un *feedback delay network*) |
| **La sortie** | En dessous de 0,7, le son ne change pas. Au-delà, il est retenu en douceur pour ne jamais dépasser 1 |

Ce calcul est environ sept fois plus lent sans optimisation. Le `Cargo.toml` à la racine compile donc ce crate avec `opt-level = 3`, même en debug. Pour y suivre le code pas à pas, retire cette option.

| Limite | Valeur |
| --- | --- |
| Notes à la fois | 256. Les suivantes sont perdues |
| Pistes | 64 |
| Orbites | 12, d'environ 1 Mo chacune |

## Ajouter quelque chose

**Changer le son d'un tambour.** Les recettes sont au début de [`synth/drum.rs`](../../oxydoras-ext-strudel/src/synth/drum.rs), dans la fonction `recipe` : quelques nombres par instrument. L'exemple `3001_first_song` permet d'écouter le résultat.

**Ajouter une fonction au langage**, comme `.rev()`. Tout est dans [`language/functions.rs`](../../oxydoras-ext-strudel/src/language/functions.rs) :

- `call` pour une fonction qui s'écrit seule, `call_method` pour celle qui suit un point ;
- `change_time` si elle ne touche qu'au temps : elle marche alors sur des notes comme sur des nombres ;
- `density` si elle multiplie les notes, pour que la limite par cycle reste juste.

**Ajouter un réglage**, comme `.lpf()` :

1. un champ dans `Note`, et sa valeur par défaut ;
2. une variante dans `Control`, avec son nom dans `from_str` ;
3. une variante dans `Setting`, avec sa lecture dans `read`, où la valeur est ramenée dans ses limites, et son effet dans `apply` ;
4. le calcul, dans `synth/voice.rs` pour un effet par note, ou `synth/orbit.rs` pour un effet partagé.

Ces fichiers se trouvent dans [`oxydoras-ext-strudel/src`](../../oxydoras-ext-strudel/src). Dans tous les cas, ajoute aussi un test, et la fonction dans les tableaux de cette documentation.

## Strudel et sa licence

Strudel est sous AGPL. En reprendre ou en traduire le code obligerait à publier Oxydoras, une fois distribué, sous une licence compatible. Ce crate est donc écrit d'après sa [documentation](https://strudel.cc/learn/mini-notation), **jamais d'après ses sources**. À respecter pour tout ajout.

En revanche, on peut le faire tourner à côté et comparer les résultats. Les tests `003_strudel.rs` et `008_strudel_songs.rs` le font avec des réponses enregistrées de Strudel 1.3.0 : les notes, leurs instants et leurs réglages sont les mêmes. Trois choses diffèrent :

- **les sons**, qui sont les nôtres, comme les réglages par défaut de l'enveloppe ;
- **le hasard**, qui suit les mêmes règles sans donner les mêmes tirages ;
- **ce qui [manque](01-ecrire-un-morceau.md#ce-qui-manque)**, et donne une erreur claire.

## Voir aussi

- Tests : `000_fraction.rs`, `001_pattern.rs`, `005_synth.rs`, `009_live.rs`.
- La [fiche Musique](../feuille-de-route/16-musique.md), pour les choix de départ.
