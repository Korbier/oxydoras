# 1. Écrire un morceau

[Sommaire](README.md) · Suivant : [Les sons et les effets](02-sons-et-effets.md)

Un morceau est un fichier texte, avec l'extension `.strudel`. Voici un exemple qui montre presque tout :

```js
setcpm(120/4)                          // 30 cycles par minute, soit 120 temps par minute

const tension = slider(0.2, 0, 1)      // un paramètre : valeur de départ, minimum, maximum

drums: s("bd*4, ~ sd ~ sd, hh*8")
bass: note("<c2 c2 eb2 f2>*8").s("sawtooth").lpf(tension.range(200, 2000))
_lead: note("c4 [eb4 g4] <bb4 g4>").s("square").decay(.1).sustain(0)
```

## Les instructions

| Écriture | Effet |
| --- | --- |
| `setcpm(30)`, `setcps(0.5)` | Règle le [tempo](#le-tempo) |
| `const nom = …` | Donne un nom à une valeur ou à un motif. `let` et `var` marchent aussi, mais un nom ne peut pas être redéfini |
| `nom: …` | Ajoute une [piste](#les-pistes) |
| `// …`, `/* … */` | Un commentaire |

Le `;` à la fin est facultatif. Une ligne qui commence par un point continue la précédente.

Il y a deux sortes de guillemets, comme dans Strudel :

- `"…"` et `` `…` `` contiennent de la [mini-notation](#la-mini-notation). Les seconds peuvent s'étendre sur plusieurs lignes ;
- `'…'` contient un texte ordinaire.

Les nombres se calculent avec `+`, `-`, `*`, `/` et des parenthèses : `setcpm(122/4)`.

## Le tempo

Tout se compte en **cycles**. `setcpm` donne le nombre de cycles par minute, et `setcps` par seconde. Sans rien, un cycle dure 2 secondes.

La musique électronique compte souvent en temps par minute, avec quatre temps par cycle. D'où l'écriture `setcpm(120/4)`, pour 120 temps par minute.

## Les pistes

Une piste est un nom, deux-points, puis des notes. Toutes les pistes se jouent ensemble.

| Écriture | Effet |
| --- | --- |
| `bass: …` | Une piste que le jeu peut couper ou rendre par son nom |
| `_bass: …` | Pareil, mais coupée au départ |
| `$: …` | Une piste sans nom : le jeu ne peut pas la désigner de façon sûre |

Deux pistes de même nom n'en font qu'une : la dernière remplace la première. Un morceau peut aussi n'avoir qu'un seul motif, sans nom.

## La mini-notation

C'est ce qui s'écrit entre guillemets. **Un cycle est partagé en parts égales**, une par élément :

| Écriture | Effet |
| --- | --- |
| `bd sd` | Deux sons, une moitié de cycle chacun |
| `~` ou `-` | Un silence, qui prend sa part |
| `[a b]` | Un groupe, qui tient dans une seule part |
| `<a b>` | Un seul des deux par cycle, à tour de rôle |
| `a, b` | Les deux ensemble |
| `a \| b` | L'un ou l'autre à chaque cycle, au hasard |
| `a*4`, `a/2` | Quatre fois plus vite, deux fois plus lentement |
| `a*<2 4>` | Une vitesse qui change à chaque cycle |
| `a!3`, `a !` | Répété trois fois, ou une fois de plus : chaque copie prend une part |
| `a@3`, `a _ _` | Trois fois plus long |
| `a(3,8)` | Trois coups répartis au mieux sur huit parts : un rythme euclidien, très courant en électro |
| `a(3,8,2)` | Le même, décalé de deux parts |
| `a?`, `a?0.2` | Retiré une fois sur deux, ou une fois sur cinq, au hasard |

Tout se combine : `"bd [sd sd]*2 <hh oh>(3,8)"`. Pour voir ce que joue un motif sans l'écouter, l'exemple `3000_patterns` l'affiche dans la console :

```sh
cargo run -p oxydoras-example --example 3000_patterns -- "bd(3,8), hh*8"
```

Le hasard est toujours le même d'un lancement à l'autre : il ne dépend que de l'instant dans le morceau.

Deux écritures de Strudel manquent : `{a b}%4`, que `<a b>*4` remplace, et `0 .. 7`.

## Les notes

`note` donne la hauteur, et `s` (ou `sound`) l'instrument. L'un peut suivre l'autre :

```js
melodie: note("c4 eb4 g4 bb4").s("triangle")
accord: note("<[c3,eb3,g3] [ab2,c3,eb3]>").s("sawtooth").lpf(800)
```

- **Un nom** : une lettre de `a` à `g`, qui vaut do pour `c`, ré pour `d`, jusqu'à si pour `b`. Puis `b` pour un bémol ou `#` pour un dièse, puis l'octave. `eb2` est donc un mi bémol grave. Sans octave, c'est la 3.
- **Un numéro** : celui du MIDI, où chaque demi-ton vaut 1. 60 est `c4`, le do du milieu du piano, et 69 le la à 440 Hz.

Sans `note`, l'instrument joue `c4`. Sans `s`, c'est un `triangle`.

**Le rythme vient de ce qui est à gauche.** Dans `note("c2 e2").lpf("400 800 1200")`, il y a deux notes. Chacune prend la valeur du filtre au moment où elle part.

## Transformer un motif

Ces fonctions suivent un motif, après un point :

| Fonction | Effet |
| --- | --- |
| `fast(2)`, `slow(2)` | Deux fois plus vite, deux fois plus lentement |
| `early(.25)`, `late(.25)` | Plus tôt ou plus tard, en cycles |
| `rev()` | À l'envers |
| `struct("1 0 1 1")` | Joue les valeurs sur ce rythme |
| `mask("<1 0>")` | Garde seulement les notes qui partent pendant un `1` |
| `euclid(3, 8)`, `euclidRot(3, 8, 2)` | Un rythme euclidien, comme `(3,8)` et `(3,8,2)` |
| `degrade()`, `degradeBy(.3)` | Retire la moitié des notes, ou trois sur dix, au hasard |
| `add`, `sub`, `mul`, `div` | Calcule avec les nombres d'un motif, avant `note` |
| `range(200, 2000)` | Étale entre deux limites un motif qui va de 0 à 1 |

Et celles-ci réunissent plusieurs motifs :

| Fonction | Effet |
| --- | --- |
| `stack(a, b)` | Ensemble |
| `cat(a, b)`, ou `slowcat` | Un par cycle, à tour de rôle |
| `seq(a, b)`, ou `sequence`, `fastcat` | À la suite, dans un seul cycle |

```js
setcpm(30)
const phrase = note("48 51 55 58".add("<0 5>")).s("sawtooth").lpf(900)

lead: cat(phrase, phrase.rev(), phrase.fast(2))
drums: stack(s("bd*4"), s("hh*8").degradeBy(.3)).mask("<1 1 1 0>")
```

`add` et les autres calculent sur des nombres. Pour transposer, écris donc des numéros plutôt que des noms.

## Les courbes

Une courbe n'a pas de notes : elle a une valeur à chaque instant, comme `sin(time)` dans un shader. Elle sert à faire varier un réglage :

```js
bass: note("c2*8").s("sawtooth").lpf(sine.range(200, 2000).slow(4)).pan(rand)
```

| Courbe | De 0 à 1, en un cycle |
| --- | --- |
| `sine`, `cosine` | Une vague |
| `saw`, `isaw` | Monte puis retombe d'un coup, ou l'inverse |
| `tri` | Monte puis descend, à vitesse constante |
| `square` | 0 pendant une moitié, 1 pendant l'autre |
| `rand` | Au hasard |

Chaque note prend sa valeur **au moment où elle part**. Le réglage ne bouge plus ensuite, même si la note est longue. Pour un filtre qui bouge pendant la note, voir [`lpenv`](02-sons-et-effets.md#le-filtre-qui-bouge).

Attention, `square` est aussi le nom d'un instrument : `s("square")` est un son, et `square` sans guillemets est une courbe.

## Les paramètres

Un paramètre est un `slider` rangé dans une constante. Le nom de la constante devient celui que le jeu utilise :

```js
const tension = slider(0.2, 0, 1)

bass: note("c2*8").s("sawtooth").lpf(tension.range(200, 2000)).gain(tension.range(.6, 1))
```

`slider(valeur, minimum, maximum)` : le minimum vaut 0 et le maximum 1, si tu ne les donnes pas. Sur strudel.cc, c'est un curseur à la souris. Dans le jeu, c'est `music.set_param("tension", 0.8)` : voir la page [Audio](../oxydoras-core/12-audio.md#jouer-un-morceau).

Un paramètre est lu au départ de chaque note. Une note déjà partie n'en tient pas compte.

## Ce qui manque

- **Écrire ses propres fonctions** (`x => …`), donc aussi `every` et `sometimes`, qui en demandent une.
- **Les gammes et les accords par leur nom** : écris les notes.
- **Les sons enregistrés**, comme `bank` ou `samples`.
- **Certains effets**, comme `vowel` ou `phaser`.

Une fonction inconnue donne une erreur avec sa ligne et sa colonne, et jamais un morceau à moitié faux.

## Les limites

Elles évitent qu'une faute de frappe bloque le jeu ou remplisse la mémoire. Un morceau normal ne les rencontre pas.

| Limite | Valeur |
| --- | --- |
| Vitesse, répétition ou longueur dans la mini-notation, et `fast` ou `slow` | 1024 |
| `fast` ou `slow` avec une valeur calculée, comme un paramètre | 64 |
| Notes par cycle, estimées à la lecture | Environ 20 000 |
| Groupes les uns dans les autres | 32 |
| Appels à la suite, `a.b().c()…` | 100 |
| Pistes | 64 |
| Tempo | De 0,001 à 20 cycles par seconde |

## Voir aussi

- Tests : `001_pattern.rs`, `002_mini_notation.rs`, `007_song_file.rs`.
- Exemples : `3000_patterns`, `3002_song_file`, et `3003_modern_song` pour un morceau complet.
