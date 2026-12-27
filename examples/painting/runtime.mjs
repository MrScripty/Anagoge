// Standalone offline example; generate the artifacts first as in README.
import { lookup } from '../../anagoge-example-output/messages.mjs';
import assert from 'node:assert/strict';
assert.equal(lookup('fr','file.save'),'Enregistrer');
assert.equal(lookup('fr-CA','tool.brush'),'Pinceau');
assert.equal(lookup('de','file.save'),'Save');
assert.equal(lookup('fr','no-such-id'),undefined);
console.log('Static French / fallback UI:', lookup('fr','app.title'), lookup('fr','file.save'));
