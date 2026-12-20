// No CacheStorage. Never persist URLs, responses or submitted journeys.
const disconnected = {
  es: ['Sin conexión', 'Sin datos', 'Reintentar'],
  ca: ['Sense connexió', 'Sense dades', 'Torna-ho a provar'],
  en: ['Offline', 'No data', 'Retry'],
  da: ['Offline', 'Ingen data', 'Prøv igen'],
  fi: ['Ei yhteyttä', 'Ei tietoja', 'Yritä uudelleen'],
  pt: ['Sem ligação', 'Sem dados', 'Tentar novamente']
};
self.addEventListener('fetch',event=>{
  if(event.request.mode!=='navigate'||event.request.method!=='GET')return;
  event.respondWith(fetch(event.request).catch(()=>{
    const code=new URL(event.request.url).searchParams.get('lang');
    const lang=Object.hasOwn(disconnected,code)?code:'es';
    const [offline,empty,retry]=disconnected[lang];
    return new Response(
      `<!doctype html><html lang="${lang}"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>Ride.rs on the storm</title><main><h1>Ride.rs on the storm</h1><p>${offline} · ${empty}</p><a href="/?lang=${lang}">${retry}</a></main></html>`,
      {headers:{'Content-Type':'text/html;charset=utf-8','Cache-Control':'no-store'}});
  }));
});
