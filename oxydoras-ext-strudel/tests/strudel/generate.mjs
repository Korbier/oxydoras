// Demande au vrai Strudel ce que donne chaque ligne de `patterns.txt`, et l'écrit dans `expected.txt`.
//
// À relancer seulement après avoir ajouté des lignes. Strudel est sous AGPL : il s'installe hors du dépôt, et ne sert qu'ici, de l'extérieur.
//
//     mkdir /tmp/strudel && cp generate.mjs /tmp/strudel && cd /tmp/strudel
//     npm install @strudel/core@1.3.0 @strudel/mini@1.3.0
//     node generate.mjs <dépôt>/oxydoras-ext-strudel/tests/strudel

import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { mini } from '@strudel/mini';

const CYCLES = 6;
const folder = process.argv[2];

const fraction = (time) => (time.d == 1 ? `${time.s * time.n}` : `${time.s * time.n}/${time.d}`);
const span = (span) => `${fraction(span.begin)} ${fraction(span.end)}`;
const value = (value) => (Array.isArray(value) ? value.join(':') : `${value}`);

const lines = [];
for (const text of readFileSync(join(folder, 'patterns.txt'), 'utf8').split('\n').filter(Boolean)) {
    lines.push(`# ${text}`);
    for (let cycle = 0; cycle < CYCLES; cycle++) {
        // Une ligne par événement : début et fin de `whole`, début et fin de `part`, valeur.
        lines.push(...mini(text).queryArc(cycle, cycle + 1).map((hap) => `${span(hap.whole)} ${span(hap.part)} ${value(hap.value)}`).sort());
    }
}
writeFileSync(join(folder, 'expected.txt'), lines.join('\n') + '\n');
