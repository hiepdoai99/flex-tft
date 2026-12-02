import {readFile} from 'node:fs/promises';
import test from 'node:test';
import assert from 'node:assert/strict';
import {normalize,extractCards,limitedMap} from '../browser-preview/server/providers.mjs';
import {createDataApi} from '../browser-preview/server/api.mjs';
const fixture=JSON.parse(await readFile(new URL('./fixtures/tftflex-19.1.json',import.meta.url)));
const seed=JSON.parse(await readFile(new URL('../data/set19.json',import.meta.url)));
const copy=()=>structuredClone(fixture);

test('real source fixture normalizes champion IDs, recipes, grades and public boards',()=>{
 const d=normalize(copy());assert.equal(d.patch,'19.1');assert.equal(d.comps.length,3);
 assert.equal(d.champions.find(c=>c.id==='DA_19_Ahri').name,'Ahri');
 assert.equal(d.items.find(i=>i.id==='DA_SpearOfShojin').components.length,2);
 assert.equal(d.augments.find(a=>a.id==='DA_ComebackStory').tier,'S');
 assert.ok(d.augments.some(a=>a.tier==='?'));
});

test('mismatched patch, PBE and cross-patch metadata are rejected',()=>{
 let f=copy();f.latest.data.version='19.2';assert.throws(()=>normalize(f),/thống nhất/);
 f=copy();f.meta.data.primary_patch.is_pbe=true;assert.throws(()=>normalize(f),/PBE/);
 f=copy();f.champions.data[0].patch='18.7';assert.throws(()=>normalize(f),/sai patch/);
});

test('locked guides are not treated as available boards',()=>{
 const f=copy();for(const p of f.posts)for(const b of p.post.data.content)b.has_lock=true;
 assert.throws(()=>normalize(f),/độ phủ/);
});

test('missing source rating stays unknown, never fabricated as S',()=>{
 const f=copy();for(const p of f.posts)p.post.data.team_set_link.patch.augment_tier_list=null;
 assert.ok(normalize(f).augments.every(a=>a.tier==='?'));
});

test('changed landing markup fails closed instead of emitting empty live data',()=>{
 assert.throws(()=>extractCards('<html>Login required</html>'),/cấu trúc/);
});

test('source access is limited to three concurrent requests',async()=>{
 let active=0,max=0;
 const result=await limitedMap([1,2,3,4,5,6],async v=>{active++;max=Math.max(max,active);await new Promise(r=>setTimeout(r,4));active--;return v*2;});
 assert.ok(max<=3);assert.deepEqual(result,[2,4,6,8,10,12]);
});

test('network outage returns clearly labelled last-good data with CORS, throttles retries',async()=>{
 let calls=0;
 const api=createDataApi({seed,fetcher:async()=>{calls++;throw new Error('offline');}});
 const request=new Request('https://example.test/api/dataset');
 const response=await api(request);
 assert.equal(response.headers.get('x-flextft-data-status'),'fallback');
 assert.equal(response.headers.get('access-control-allow-origin'),'*');
 assert.equal((await response.json()).updated_at,seed.updated_at);
 const count=calls;await api(request);assert.equal(calls,count);
});

test('API preflight is supported and writes are rejected',async()=>{
 const api=createDataApi({seed,fetcher:async()=>{throw new Error('must not fetch');}});
 assert.equal((await api(new Request('https://example.test/api/dataset',{method:'OPTIONS'}))).status,204);
 assert.equal((await api(new Request('https://example.test/api/dataset',{method:'POST'}))).status,405);
});

function fixtureFetcher({changePatch=false}={}) {
 let calls=0,latestReads=0;
 const html=`Top 10 đội hình · v19.1 `+fixture.cards.cards.map(c=>`<a class="arcana-comp" href="/vi/meta/set-19/${c.slug}"><span class="arcana-comp-tier">${c.tier}</span><span class="arcana-comp-name">${c.name}</span></a>`).join('');
 const fetcher=async url=>{
  calls++;
  const p=new URL(url).pathname;
  if(p==='/vi')return new Response(html);
  if(p==='/api/our-meta')return Response.json(fixture.meta);
  if(p==='/api/latest-patch-by-set/set-19'){
   latestReads++;const data=structuredClone(fixture.latest);
   if(changePatch && latestReads>1)data.data.version='19.2';
   return Response.json(data);
  }
  const catalog=p.match(/^\/api\/all-(champions|items|traits|augments)-by-patch\/19\.1$/)?.[1];
  if(catalog)return Response.json(fixture[catalog]);
  const post=fixture.posts.find(v=>p==='/api/find-post-by-slug/'+v.card.slug);
  if(post)return Response.json(post.post);
  throw new Error('Unexpected upstream route: '+p);
 };
 return {fetcher,getCalls:()=>calls};
}

test('successful concurrent updates share source fetch and subsequent requests use cache',async()=>{
 const {fetcher,getCalls}=fixtureFetcher();
 const api=createDataApi({seed,fetcher});
 const request=new Request('https://example.test/api/dataset');
 const [a,b]=await Promise.all([api(request),api(request)]);
 assert.equal(a.headers.get('x-flextft-data-status'),'live');
 assert.equal((await a.json()).comps.length,3);assert.equal((await b.json()).patch,'19.1');
 assert.equal(getCalls(),11);
 const count=getCalls();const cached=await api(request);
 assert.equal(cached.headers.get('x-flextft-data-status'),'cache');assert.equal(getCalls(),count);
});

test('patch changing during download falls back without replacing last-good snapshot',async()=>{
 const {fetcher}=fixtureFetcher({changePatch:true});
 const api=createDataApi({seed,fetcher});
 const response=await api(new Request('https://example.test/api/dataset'));
 assert.equal(response.headers.get('x-flextft-data-status'),'fallback');
 assert.equal((await response.json()).updated_at,seed.updated_at);
});
