/** Search includes named user properties and descendant category paths without identity inference. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
const exports = {};
vm.runInNewContext(
  ts.transpileModule(
    await readFile(
      new URL('../src/editors/cable-library/cable-browser-tree.ts', import.meta.url),
      'utf8',
    ),
    { compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 } },
  ).outputText,
  { exports, require: () => ({}) },
);
const categories = [
  { id: 'data', parent: null, name: 'Data' },
  { id: 'signal', parent: 'data', name: 'Signal' },
];
const row = {
  name: 'Cable A',
  description: 'Twisted pairs',
  manufacturer: 'Maker',
  part_number: 'A-4',
  reference: 'Datasheet',
  cores: '4',
  tags: ['Flexible'],
  category: 'signal',
  attributes: { insulation: 'XLPE' },
  groups: [{ name: 'Installation', properties: [{ label: 'Bend radius', value: '40 mm' }] }],
  properties: [{ label: 'Jacket material', value: 'PUR' }],
};
test('cable search combines case-insensitive tags, category paths and meaningful custom labels/values', () => {
  assert.equal(exports.matchesCable(row, categories, 'data pur flexible jacket'), true);
  assert.equal(exports.matchesCable(row, categories, 'signal maker 4'), true);
  assert.equal(exports.matchesCable(row, categories, 'XLPE installation bend 40'), true);
  assert.equal(exports.matchesCable(row, categories, 'power'), false);
  assert.equal(exports.matchesCable(row, categories, ''), true);
});
test('category scope includes descendants and unparented entries stay independent', () => {
  assert.equal(exports.inCategory(categories, 'signal', 'data'), true);
  assert.equal(exports.inCategory(categories, 'data', 'signal'), false);
  assert.equal(exports.inCategory(categories, null, 'data'), false);
  assert.equal(exports.categoryPath(categories, 'signal'), 'Data / Signal');
});

test('library lists use authored revision order when no current recommendation exists', () => {
  const older = { ...row, definition: 'a', number: '1', key: 'a:older', recommended: false };
  const newer = { ...older, number: '2', key: 'a:newer' };
  assert.equal(exports.currentCableTypes([newer, older])[0].key, 'a:newer');
  assert.equal(
    exports.currentCableTypes([newer, { ...older, recommended: true }])[0].key,
    'a:older',
  );
});
