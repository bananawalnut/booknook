// SPDX-License-Identifier: MIT OR Apache-2.0
// Reproduce the fixed synthetic Castalia v2 compatibility vector using Node/OpenSSL,
// independently of the Rust signing implementation. Seeds 1/2 are public test data.
// Run: node crates/core/tests/fixtures/independent-v2-receipt.cjs
const {createPrivateKey, createPublicKey, createHash, sign, verify} = require('node:crypto');
const canonical = value => JSON.stringify(sort(value));
function sort(value) {
  if (Array.isArray(value)) return value.map(sort);
  if (value && typeof value === 'object') return Object.fromEntries(Object.keys(value).sort().map(k => [k, sort(value[k])]));
  return value;
}
const digest = value => createHash('sha256').update(value).digest('hex');
function key(byte) {
  return createPrivateKey({key:Buffer.concat([Buffer.from('302e020100300506032b657004220420','hex'),Buffer.alloc(32,byte)]),format:'der',type:'pkcs8'});
}
const issuer = key(1), holder = key(2);
const pub = key => createPublicKey(key).export({format:'der',type:'spki'}).subarray(-32).toString('hex');
function signed(key, domain, value) {
  const data = Buffer.from(domain + '\0' + canonical(value));
  const signature = sign(null,data,key);
  if (!verify(null,data,createPublicKey(key),signature)) throw Error('Independent signature verification failed');
  return signature.toString('hex');
}
const caller = {kind:'terminal',id:'booknook-test'};
const actor = pub(holder);
const policy = {pins:[{issuer:'test-issuer',key_id:'test-key',public_key:pub(issuer),audience:'booknook-test',callers:[caller]}],expected_caller:caller,audience:'booknook-test',actor,action:'social.publish',policy_digest:digest('policy')};
const payload = 'selected';
const action = {schema:'booknook.authorized-action.v1',action:'social.publish',actor,payload_digest:digest(payload),resource_version:7,idempotency_key:'test-once'};
const bytes = canonical(action);
const disclosure = {title:'Publish selected content',statements:['Only the reviewed selection will leave this device.']};
const claims = {schema:'castalia.request-credential.v1',issuer:'test-issuer',key_id:'test-key',holder_public_key:actor,audience:'booknook-test',caller,request_digest_sha256:digest(bytes),disclosure_digest_sha256:digest(canonical(disclosure)),policy_digest_sha256:policy.policy_digest,nonce:'11'.repeat(16),issued_at:100,expires_at:220};
const credential = {claims,signature:signed(issuer,'castalia.request-credential.v1/signature',claims)};
const unsigned = {schema:'castalia.credential-presentation.v2',holder_public_key:actor,issuer:'test-issuer',key_id:'test-key',audience:'booknook-test',caller,request_digest_sha256:digest(bytes),credential_digest_sha256:digest(canonical(credential)),disclosure_digest_sha256:digest(canonical(disclosure)),nonce:'22'.repeat(16),issued_at:101,expires_at:161};
const presentation = {...unsigned,signature:signed(holder,'castalia.credential-presentation.v2/signature',unsigned)};
const request = {schema:'castalia.credential-presentation-request.v2',request_bytes_base64:Buffer.from(bytes).toString('base64'),disclosure,credential};
process.stdout.write(JSON.stringify({source:'Independent Node.js/OpenSSL Ed25519 producer; public synthetic seeds 1 and 2; ASCII canonical JSON',payload,resource_version:7,now:110,request,presentation,policy},null,2)+'\n');
