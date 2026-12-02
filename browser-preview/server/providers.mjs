// Public, unauthenticated TFT Flex metadata only. Never evaluate remote JS,
// forward user credentials, or request locked article blocks.
export const SOURCE = 'https://tftflex.com';
export const SET = 19;
export const TTL_SECONDS = 1800;
const LIMIT = 8 * 1024 * 1024;
const COMPONENTS = {
  DA_Component_BFSword: 'sword', DA_Component_RecurveBow: 'bow',
  DA_Component_NeedlesslyLargeRod: 'rod', DA_Component_TearOfTheGoddess: 'tear',
  DA_Component_ChainVest: 'vest', DA_Component_NegatronCloak: 'cloak',
  DA_Component_GiantsBelt: 'belt', DA_Component_SparringGloves: 'glove',
};
export const TIERS = new Set(['S', 'A+', 'A', 'B+', 'B', 'C', 'D', '?']);
const array = v => Array.isArray(v) ? v : [];
const vi = v => array(v.locales).find(l => l.code === 'vi') ?? {};
const text = value => String(value ?? '').replace(/<[^>]*>/g, ' ').replace(/&amp;/g, '&').replace(/&nbsp;/g, ' ').replace(/\s+/g, ' ').trim();
const tier = value => TIERS.has(String(value).toUpperCase()) ? String(value).toUpperCase() : '?';
const locked = b => Boolean(b.has_lock) || (b.lock !== undefined && b.lock !== null && ![0, '0', false].includes(b.lock));

export function extractCards(html) {
  const patch = html.match(/Top 10[^<]{0,80}|Top 10[\s\S]{0,200}/)?.[0]?.match(/(?:v|Patch\s*)(\d+\.\d+[a-z]?)/i)?.[1]
    ?? html.match(/(?:v|Patch\s*)(19\.\d+[a-z]?)/i)?.[1];
  const cards = [];
  for (const match of html.matchAll(/<a\b[^>]*class="[^"]*arcana-comp[^"]*"[^>]*href="([^\"]+)"[^>]*>([\s\S]*?)<\/a>/g)) {
    const slug = match[1].match(/^\/vi\/meta\/set-19\/([a-z0-9-]+)$/)?.[1];
    const grade = match[2].match(/class="arcana-comp-tier"[^>]*>([^<]+)/)?.[1];
    const name = text(match[2].match(/class="arcana-comp-name"[^>]*>([^<]+)/)?.[1]);
    if (slug && grade && !cards.some(c => c.slug === slug)) cards.push({slug, tier: tier(grade), name});
  }
  if (!patch || cards.length < 3) throw new Error('Trang meta không còn đúng cấu trúc Set 19; giữ dữ liệu cũ.');
  return {patch, cards: cards.slice(0, 15)};
}

function role(raw) {
  const value = String(vi(raw).role ?? array(raw.locales).find(l => l.role)?.role ?? '');
  if (/tank/i.test(value)) return 'tank';
  if (/^(AP|Magic)/i.test(value)) return 'ap';
  if (/^(AD|Attack)/i.test(value)) return 'ad';
  return 'support';
}

function tagsForAugment(raw) {
  // Explicitly heuristic: used for fit, never to invent a source tier.
  const value = text(array(raw.locales).find(l => l.code === 'en')?.desc).toLowerCase();
  const tags = [];
  if (/\bgold\b|interest|economy/.test(value)) tags.push('economy');
  if (/experience|\bxp\b|level up/.test(value)) tags.push('fast_level');
  if (/attack damage|attack speed/.test(value)) tags.push('ad');
  if (/ability power|magic damage/.test(value)) tags.push('ap');
  if (/armor|resist|damage|shield|attack speed|omnivamp/.test(value)) tags.push('combat');
  if (/item|component|anvil/.test(value)) tags.push('items');
  if (/player health|tactician.*health/.test(value)) tags.push('health');
  return tags;
}

export function normalize({meta, latest, champions, items, traits, augments, cards, posts, fetchedAt = new Date().toISOString()}) {
  const patch = latest?.data?.version;
  if (meta?.data?.actual_showing_set !== SET || meta?.data?.primary_patch?.version !== patch || !/^19\.\d+[a-z]?$/.test(patch ?? '') || cards.patch !== patch) {
    throw new Error('Nguồn không thống nhất Set 19 / patch. Không trộn phiên bản.');
  }
  if (meta.data.primary_patch.is_pbe === true) throw new Error('Patch nguồn đang là PBE, chưa được dùng làm bản live.');
  const collections = {champions: champions?.data, items: items?.data, traits: traits?.data, augments: augments?.data};
  for (const [label, entries] of Object.entries(collections)) {
    if (!Array.isArray(entries) || !entries.length || entries.some(e => e.patch !== patch)) throw new Error(`Danh mục ${label} trống hoặc sai patch.`);
  }
  const normalizedTraits = collections.traits.map(t => ({id:t.key, name:vi(t).name || t.name,
    breakpoints:[...new Set(array(t.logic_trait_sets).map(x => Number(x.min_units)).filter(n => Number.isInteger(n) && n > 0))].sort((a,b)=>a-b)})).filter(t => t.breakpoints.length);
  const traitIds = new Set(normalizedTraits.map(t => t.id));
  const names = new Map();
  for (const c of collections.champions) names.set(vi(c).name || c.name, (names.get(vi(c).name || c.name) || 0) + 1);
  const normalizedChampions = collections.champions.filter(c => c.worth >= 1 && c.worth <= 7).map(c => ({
    id:c.key, name:(vi(c).name || c.name) + (names.get(vi(c).name || c.name)>1 ? ' · '+(c.traits?.[0]?.name || c.key) : ''), cost:c.worth, role:role(c), traits:[...new Set(array(c.traits).map(t => t.id))],
    unlock_condition:text(c.unlock_condition?.vi || c.unlock_condition?.en) || null,
  }));
  if (normalizedChampions.some(c => c.traits.some(id => !traitIds.has(id)))) throw new Error('Thiếu danh mục tộc hệ của tướng.');
  const normalizedItems = collections.items.filter(i => array(i.composition).length === 2 && i.composition.every(id => COMPONENTS[id])).map(i => ({
    id:i.key, name:vi(i).name || i.name, components:i.composition.map(id => COMPONENTS[id]),
  }));
  const champIds = new Set(normalizedChampions.map(c => c.id));
  const itemIds = new Set(normalizedItems.map(i => i.id));
  const allItems = new Map(collections.items.map(i => [i.key,i]));
  const tierMap = new Map();
  let tierSource = '';
  for (const {card, post} of posts) {
    const data = post?.data;
    const sourcePatch = data?.team_set_link?.patch;
    if (!sourcePatch || sourcePatch.version !== patch || data.team_set_link.need_perm !== 'none') continue;
    const buckets = sourcePatch.augment_tier_list?.content;
    if (!Array.isArray(buckets) || locked(sourcePatch.augment_tier_list)) continue;
    for (const row of buckets) for (const entity of array(row.entities)) {
      if (entity.type === 'augment') tierMap.set(entity.entity_key, tier(row.label));
    }
    tierSource = `${SOURCE}/vi/meta/set-19/${card.slug}`;
    break;
  }
  const normalizedAugments = collections.augments.map(a => ({
    id:a.key, name:vi(a).name || a.name, tier:tierMap.get(a.key) ?? '?',
    description:text(vi(a).desc || array(a.locales).find(l => l.code === 'en')?.desc).slice(0,2000),
    tags:tagsForAugment(a), source:tierMap.has(a.key) ? `TFT Flex · ${patch} · ${tierSource}` : `TFT Flex · metadata ${patch}; chưa có tier`,
  }));
  const skipped = [];
  const comps = [];
  for (const {card,post} of posts) {
    const p = post?.data;
    if (!p || p.team_set_link?.patch?.version !== patch || p.team_set_link?.need_perm !== 'none') { skipped.push(`${card.slug}: khác patch hoặc không công khai`); continue; }
    const board = array(p.content).find(b => b.__component === 'post.game-team' && !locked(b) && b.style?.summary_type === 'main_board' && (!b.tab_slug || b.tab_slug === 'main'));
    const entities = array(board?.entities).filter(e => e.type === 'champion');
    if (!entities.length || entities.length > 10 || entities.some(e => !champIds.has(e.entity_key))) { skipped.push(`${card.slug}: khung bài không hỗ trợ`); continue; }
    const equipped = entities.map(e => ({entity:e, craftable:array(e.attachments).filter(a => a.type === 'item' && itemIds.has(a.code))}));
    const main = equipped.filter(e => ['ad','ap'].includes(normalizedChampions.find(c => c.id === e.entity.entity_key)?.role))
      .sort((a,b)=>b.craftable.length-a.craftable.length)[0];
    if (!main || !main.craftable.length) { skipped.push(`${card.slug}: thiếu đồ carry xác nhận được`); continue; }
    const carryId = main.entity.entity_key;
    const carry = normalizedChampions.find(c => c.id === carryId);
    const conditions = [...new Set(entities.flatMap(e => array(e.attachments).filter(a => a.type === 'item' && allItems.has(a.code) && !itemIds.has(a.code)).map(a => vi(allItems.get(a.code)).name || allItems.get(a.code).name)))];
    const isReroll = /reroll/i.test(card.name) || carry.cost <= 3;
    const targetLevel = Math.max(4,entities.length,isReroll ? (carry.cost <= 1 ? 5 : carry.cost === 2 ? 6 : 7) : carry.cost >= 5 ? 9 : 8);
    if (targetLevel > 10) { skipped.push(`${card.slug}: vượt cấp hỗ trợ`); continue; }
    comps.push({id:`flex-${card.slug}`,name:card.name || p.title,tier:card.tier,
      style:isReroll?'reroll':targetLevel>=9?'fast_9':'fast_8',target_level:targetLevel,carry:carryId,
      units:[...new Set(entities.map(e=>e.entity_key))],items:main.craftable.slice(0,3).map(a=>a.code),
      augment_tags:[carry.role,'combat',...(isReroll?[]:['fast_level'])],
      notes:`Khung công khai từ TFT Flex. Hướng kinh tế được suy ra từ carry/cấp, không phải mô phỏng. ${conditions.length ? 'Có trang bị đặc biệt trong bản nguồn: '+conditions.join(', ')+'. MVP chưa xét điều kiện sở hữu các món này.' : ''}`.trim(),
      source:`${SOURCE}/vi/meta/set-19/${card.slug}`});
  }
  if (normalizedChampions.length < 50 || normalizedItems.length < 20 || normalizedTraits.length < 20 || normalizedAugments.length < 100 || comps.length < 3) throw new Error('Dữ liệu chưa đủ độ phủ; không thay bản đang dùng.');
  const sources = [
    {name:'TFT Flex · API công khai',url:`${SOURCE}/api/latest-patch-by-set/set-19`,status:`Đã tải ${patch} · ${fetchedAt}`},
    {name:'TFT Flex · đội hình và tier lõi',url:`${SOURCE}/vi`,status:`${comps.length} khung công khai · ${tierMap.size} lõi có tier; không dùng guide bị khóa`},
    {name:'TFT Flow · đối chiếu',url:'https://tftflow.com/',status:'Đã khảo sát dữ liệu Set 19; không trộn vào snapshot TFT Flex'},
  ];
  return {schema_version:1,set:'Set 19',patch,updated_at:fetchedAt,demo:false,
    notes:`Dữ liệu đọc từ endpoint công khai TFT Flex, cùng patch ${patch}. Tier do nguồn biên soạn; không phải win rate. Nhóm lõi và hướng kinh tế là suy luận từ mô tả/khung. Bỏ qua ${skipped.length} bài không đủ dữ liệu. Nguồn metadata có đường dẫn asset PBE; chưa đối chiếu trực tiếp client game.`,
    sources,champions:normalizedChampions,traits:normalizedTraits,items:normalizedItems,augments:normalizedAugments,comps};
}

export async function limitedMap(values, fn, concurrency = 3) {
  const results = new Array(values.length);
  let next = 0;
  await Promise.all(Array.from({length:Math.min(values.length,concurrency)},async()=>{
    while (next < values.length) { const index=next++; results[index]=await fn(values[index],index); }
  }));
  return results;
}

export async function fetchDataset(fetcher = fetch, options = {}) {
  const warnings = [];
  const read = async (path, asJson = true) => {
    const url = SOURCE + path;
    const controller = new AbortController();
    const timeout = setTimeout(()=>controller.abort(),15000);
    try {
      const response = await fetcher(url,{headers:{'User-Agent':'Mozilla/5.0 (compatible; FlexTFT/0.2; public-data-reader)','Accept':asJson?'application/json':'text/html'},signal:controller.signal});
      if (!response.ok) throw new Error(`Nguồn trả HTTP ${response.status}: ${path}`);
      const reader = response.body?.getReader();
      let bytes = 0, value='';
      if (reader) {
        const decoder = new TextDecoder();
        while (true) { const {done,value:chunk}=await reader.read(); if(done)break; bytes+=chunk.byteLength; if(bytes>LIMIT){await reader.cancel();throw new Error('Dữ liệu nguồn quá lớn');} value+=decoder.decode(chunk,{stream:true}); }
        value+=decoder.decode();
      } else { value=await response.text();if(value.length>LIMIT)throw new Error('Dữ liệu nguồn quá lớn'); }
      return asJson?JSON.parse(value):value;
    } finally { clearTimeout(timeout); }
  };
  const [meta,latest,homepage] = await Promise.all([read('/api/our-meta'),read('/api/latest-patch-by-set/set-19'),read('/vi',false)]);
  const patch=latest?.data?.version;
  if (!/^19\.\d+[a-z]?$/.test(patch??''))throw new Error('Nguồn không cung cấp patch Set 19 hợp lệ.');
  const cards=extractCards(homepage);
  const [champions,items,traits,augments]=await limitedMap(['champions','items','traits','augments'],name=>read(`/api/all-${name}-by-patch/${patch}`));
  const posts=await limitedMap(cards.cards,async card=>{
    try{return {card,post:await read(`/api/find-post-by-slug/${card.slug}`)};}
    catch(e){warnings.push(`${card.slug}: ${e.message}`);return {card,post:null};}
  });
  const end=await read('/api/latest-patch-by-set/set-19');
  if(end?.data?.version!==patch)throw new Error('Patch thay đổi trong lúc tải. Hãy thử lại.');
  const dataset=normalize({meta,latest,champions,items,traits,augments,cards,posts,fetchedAt:options.fetchedAt});
  if(warnings.length)dataset.notes+=` ${warnings.length} yêu cầu đọc bài thất bại.`;
  return dataset;
}
