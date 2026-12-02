import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const site=path.join(root,'browser-preview');
const out=path.join(site,'dist');
const manifest=JSON.parse(fs.readFileSync(path.join(site,'.openai/hosting.json'),'utf8'));
if(manifest.static)throw new Error('Online API requires Worker hosting; remove static.directory');
const providers=fs.readFileSync(path.join(site,'server/providers.mjs'),'utf8').replace(/^export /gm,'');
const api=fs.readFileSync(path.join(site,'server/api.mjs'),'utf8').replace(/^import .*?;\n/gm,'').replace(/^export /gm,'');
const seed=fs.readFileSync(path.join(root,'data/set19.json'),'utf8');
const assets={};
for(const [name,type] of [['index.html','text/html; charset=utf-8'],['app.js','text/javascript; charset=utf-8'],['pkg/flex_tft.js','text/javascript; charset=utf-8'],['pkg/flex_tft_bg.wasm','application/wasm'],['DejaVuSans-LICENSE.txt','text/plain; charset=utf-8']]){
 assets['/'+name]={type,base64:fs.readFileSync(path.join(site,'web',name)).toString('base64')};
}
const source=`${providers}\n${api}\nconst SEED=${seed};\nconst ASSETS=${JSON.stringify(assets)};\nconst dataApi=createDataApi({seed:SEED});\nexport default { async fetch(request,env,ctx) {\n const url=new URL(request.url);\n if(url.pathname==='/api/dataset')return dataApi(request,ctx);\n if(!['GET','HEAD'].includes(request.method))return new Response('Method not allowed',{status:405});\n const asset=ASSETS[url.pathname==='/'?'/index.html':url.pathname];\n if(!asset)return new Response('Not found',{status:404});\n const bytes=Uint8Array.from(atob(asset.base64),c=>c.charCodeAt(0));\n return new Response(request.method==='HEAD'?null:bytes,{headers:{'Content-Type':asset.type,'Cache-Control':'public, max-age=0, must-revalidate','X-Content-Type-Options':'nosniff'}});\n}};\n`;
fs.rmSync(out,{recursive:true,force:true});fs.mkdirSync(path.join(out,'server'),{recursive:true});
fs.mkdirSync(path.join(out,'.openai'),{recursive:true});
fs.writeFileSync(path.join(out,'server/index.js'),source);
fs.writeFileSync(path.join(out,'.openai/hosting.json'),JSON.stringify(manifest,null,2)+'\n');
console.log('Built Worker with same-origin data API:',source.length,'bytes');
