import {fetchDataset, TTL_SECONDS} from './providers.mjs';

const CORS = {'Access-Control-Allow-Origin':'*','Access-Control-Allow-Methods':'GET, OPTIONS',
  'Access-Control-Expose-Headers':'X-FlexTFT-Data-Status, X-FlexTFT-Updated-At'};

export function createDataApi({seed, fetcher=fetch, cache, now=()=>Date.now()} = {}) {
  let lastGood=seed;
  let memory=null;
  let expires=0;
  let inFlight=null;
  let retryAfter=0;
  const makeResponse=(data,status,message='')=>new Response(JSON.stringify(data),{status:200,headers:{...CORS,
    'Content-Type':'application/json; charset=utf-8','Cache-Control':status==='fallback'?'no-store':`public, max-age=${TTL_SECONDS}`,
    'X-FlexTFT-Data-Status':status,'X-FlexTFT-Updated-At':data.updated_at,
    ...(message?{'X-FlexTFT-Source-Error':encodeURIComponent(message.slice(0,300))}:{})}});
  return async function dataApi(request, ctx={waitUntil:()=>{}}) {
    if(request.method==='OPTIONS')return new Response(null,{status:204,headers:CORS});
    if(request.method!=='GET')return new Response('Method not allowed',{status:405,headers:{...CORS,Allow:'GET, OPTIONS'}});
    if(memory && now()<expires)return makeResponse(memory,'cache');
    const key=new Request(new URL('/api/dataset?schema=1&set=19',request.url));
    const backupKey=new Request(new URL('/api/last-good?schema=1&set=19',request.url));
    const cacheStore=cache??globalThis.caches?.default;
    if(cacheStore){
      try{
        const response=await cacheStore.match(key);
        if(response){const data=await response.json();memory=data;lastGood=data;expires=now()+60000;return makeResponse(data,'cache');}
      }catch{}
    }
    if(now()<retryAfter)return makeResponse(lastGood,'fallback','Đang chờ thử lại nguồn; tiếp tục dùng snapshot gần nhất.');
    if(!inFlight)inFlight=(async()=>{
      try{
        const dataset=await fetchDataset(fetcher);
        lastGood=dataset;memory=dataset;expires=now()+TTL_SECONDS*1000;
        if(cacheStore){
          const update=Promise.all([
            cacheStore.put(key,makeResponse(dataset,'live')),
            cacheStore.put(backupKey,new Response(JSON.stringify(dataset),{headers:{'Content-Type':'application/json','Cache-Control':'public, max-age=604800'}})),
          ]).catch(()=>{});
          ctx.waitUntil(update);
        }
        return {data:dataset,status:'live'};
      }catch(error){
        retryAfter=now()+60000;
        if(cacheStore){try{const cached=await cacheStore.match(backupKey);if(cached)lastGood=await cached.json();}catch{}}
        return {data:lastGood,status:'fallback',message:String(error?.message??error)};
      }finally{inFlight=null;}
    })();
    const result=await inFlight;
    return makeResponse(result.data,result.status,result.message);
  };
}
