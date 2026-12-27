// Demande au vrai Strudel ce que joue chaque morceau de `songs`, et l'écrit à côté, dans un fichier `.txt`.
//
// À relancer seulement après avoir changé un morceau. Voir `generate.mjs` pour l'installation, avec un paquet de plus :
//
//     npm install @strudel/core@1.3.0 @strudel/mini@1.3.0 @strudel/transpiler@1.3.0
//     node generate-songs.mjs <dépôt>/oxydoras-ext-strudel/tests/strudel/songs

import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import * as core from '@strudel/core';
import { mini } from '@strudel/mini';
import { transpiler } from '@strudel/transpiler';

const CYCLES = 6;
const folder = process.argv[2];
const fraction = (time) => (time.d == 1 ? `${time.s * time.n}` : `${time.s * time.n}/${time.d}`);
// Une note par son nom ou son numéro, toujours écrite avec son numéro.
const value = (key, value) => (key === 'note' && typeof value === 'string' ? core.noteToMidi(value) : value);

for (const file of readdirSync(folder).filter((file) => file.endsWith('.strudel'))) {
    // Le site donne chaque piste à `p`, et le tempo à `setcps` ou `setcpm`. Ici, on les note seulement.
    const tracks = new Map();
    const lines = [];
    core.Pattern.prototype.p = function (name) {
        tracks.set(name === '$' ? `$:${tracks.size + 1}` : name, this);
        return this;
    };
    const scope = {
        ...core,
        // Le traducteur ajoute la place du texte dans le fichier : elle ne sert qu'à l'affichage du site.
        m: (text) => mini(text),
        setcps: (speed) => lines.push(`cps ${speed}`),
        setcpm: (speed) => lines.push(`cps ${speed / 60}`),
        sliderWithID: (_id, start) => core.pure(start),
    };
    // Dans une chaîne, `"0 1".add(2)` marche sur le site parce que le traducteur en fait un motif.
    const { output } = transpiler(readFileSync(join(folder, file), 'utf8'), { emitMiniLocations: false });
    // Le bloc laisse un morceau donner à une constante le nom d'une fonction de Strudel.
    new Function(...Object.keys(scope), `{ ${output} }`)(...Object.values(scope));

    for (const [name, pattern] of tracks) {
        const notes = pattern.queryArc(0, CYCLES).filter((hap) => hap.hasOnset());
        lines.push(...notes.map((hap) => [name, fraction(hap.whole.begin), fraction(hap.whole.end), ...Object.entries(hap.value).map(([key, it]) => `${key}=${value(key, it)}`)].join(' ')).sort());
    }
    writeFileSync(join(folder, file.replace('.strudel', '.txt')), lines.join('\n') + '\n');
}
