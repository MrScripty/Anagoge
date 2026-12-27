// Standalone offline example; generate the artifacts first as in README.
import { lookup } from '../../anagoge-example-output/messages.mjs';
import assert from 'node:assert/strict';
assert.equal(lookup('fr','file.save'),'Enregistrer');
assert.equal(lookup('fr-CA','tool.brush'),'Pinceau');
assert.equal(lookup('de','file.save'),'Save');
assert.equal(lookup('fr','no-such-id'),undefined);
// Migration of a literal: before, renderLabel("Save"); after, resolve its stable ID.
function label(locale,id,sourceLiteral){
 return lookup(locale,id) ?? sourceLiteral;
}
assert.equal(label('fr','file.save','Save'),'Enregistrer');
assert.equal(label('zz','file.save','Save'),'Save');
assert.equal(label('fr','future.action','Future action'),'Future action');
// Keep "Save" and its context in source.json. If the English UI wording changes,
// edit that catalogue and the literal together; export does not parse your code.
console.log('Static French / fallback UI:', label('fr','app.title','Painting workspace'), label('fr','file.save','Save'));
