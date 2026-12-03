/**
 * 行选择逻辑的单测。直接跑：`node tests/list-selection.test.mjs`
 */
import assert from 'node:assert/strict';
import { resolveRowSelection } from '../src/lib/list-selection.ts';

const rows = ['a', 'b', 'c', 'd'].map((id) => ({ build: { id } }));
const click = { ctrlKey: false, metaKey: false, shiftKey: false };
const ctrl = { ...click, ctrlKey: true };
const shift = { ...click, shiftKey: true };

let passed = 0;
function check(name, actual, expected) {
	assert.deepEqual(actual, expected);
	passed += 1;
	console.log(`ok ${passed} - ${name}`);
}

check('plain click single-selects and moves anchor', resolveRowSelection(rows[2], click, rows, new Set(['a', 'c']), 'b', 'library'), { next: new Set(['c']), anchor: 'c' });
check('ctrl adds', resolveRowSelection(rows[1], ctrl, rows, new Set(['a']), 'a', 'library'), { next: new Set(['a', 'b']), anchor: 'b' });
check('meta removes', resolveRowSelection(rows[1], { ...click, metaKey: true }, rows, new Set(['a', 'b']), 'a', 'library'), { next: new Set(['a']), anchor: 'b' });
check('shift selects range downward', resolveRowSelection(rows[3], shift, rows, new Set(['a']), 'a', 'library'), { next: new Set(['a', 'b', 'c', 'd']), anchor: 'a' });
check('shift selects range upward and keeps anchor', resolveRowSelection(rows[0], shift, rows, new Set(['c']), 'c', 'library'), { next: new Set(['a', 'b', 'c']), anchor: 'c' });
check('shift without anchor single-selects', resolveRowSelection(rows[1], shift, rows, new Set(), null, 'library'), { next: new Set(['b']), anchor: 'b' });
check('shift with stale anchor single-selects', resolveRowSelection(rows[1], shift, rows, new Set(), 'zzz', 'library'), { next: new Set(['b']), anchor: 'b' });
check('non-library mode ignores ctrl', resolveRowSelection(rows[1], ctrl, rows, new Set(['a']), 'a', 'downloads'), { next: new Set(['b']), anchor: 'b' });
check('non-library mode ignores shift', resolveRowSelection(rows[3], shift, rows, new Set(['a']), 'a', 'downloads'), { next: new Set(['d']), anchor: 'd' });
check('shift on row outside rows single-selects', resolveRowSelection({ build: { id: 'x' } }, shift, rows, new Set(), 'a', 'library'), { next: new Set(['x']), anchor: 'x' });

console.log(`all ${passed} checks passed`);
