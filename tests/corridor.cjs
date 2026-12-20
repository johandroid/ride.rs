const {chromium}=require('playwright'),assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||'/usr/bin/chromium',args:['--enable-unsafe-swiftshader']});
 try{
 const p=await browser.newPage({viewport:{width:1440,height:940}});
 p.on('console',m=>{if(m.type()==='error')console.log(m.text().slice(0,250))});
 p.on('pageerror',console.error);
 p.on('request',req=>{if(req.url().startsWith("https:"))throw Error("unexpected external request")});
 await p.goto(new URL('/?view=classic',process.env.URL||'http://127.0.0.1:18088').href);
 await p.waitForSelector('.endpoint',{timeout:15000});
 await p.waitForTimeout(1200);
 console.log('places, cameras, events:',await p.locator('.place').count(),await p.locator('.marker.camera').count(),await p.locator('.marker.event').count());
 console.log((await p.locator('.reports').innerText()).slice(0,450));
 await p.waitForSelector('.conditions .metrics',{timeout:5000});
 console.log((await p.locator('.wxbody').innerText()).slice(0,600));
 await p.screenshot({path:'private-trip/map.png'});
 await p.setViewportSize({width:390,height:844});
 await p.waitForTimeout(950);
 await p.screenshot({path:'private-trip/mobile.png'});
 await p.locator('.atlas').evaluate(el=>el.scrollIntoView({block:'center'}));
 for(const el of await p.locator(".endpoint,.marker").all()){const b=await el.boundingBox();assert(b.x>=0&&b.x+b.width<=390&&b.y>=0&&b.y+b.height<=844)};
 assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
 await p.locator('.poi.camera').first().click({timeout:4000});
 await p.waitForSelector('.mapinfo a');
 assert((await p.locator('.mapinfo a').getAttribute('href')).startsWith("https://mct.gencat.cat/"));
 await p.locator('.fit').click();
 assert.equal(await p.locator('.mapinfo').count(),0);
 await p.locator('.wxexpand').click();
 assert.equal(await p.locator('.wxtable tbody tr').count(),16);
 const first=await p.locator('.wxtable tbody td').first().innerText();
 const date=p.locator('.pickers input[type=date]'), time=p.locator('.pickers input[type=time]');
 const min=await date.getAttribute('min'),max=await date.getAttribute('max');
 assert(Date.parse(max)-Date.parse(min)<=5*86400000);
 const tomorrow=new Date(Date.parse(min)+86400000).toISOString().slice(0,10);
 const [day,hour]=(process.env.TEST_FORECAST||tomorrow+"T08:15").split("T");
 await date.fill(day);
 await p.waitForFunction(t=>document.querySelector('.wxtable tbody td')?.innerText!==t,first,{timeout:5000});
 await time.fill(hour);
 await p.waitForFunction(h=>document.querySelector('.wxmeta')?.innerText.includes(h+':00'),hour.slice(0,2),{timeout:5000});
 if(process.env.TEST_FORECAST){
   await p.locator('.marker.meteo').first().click({timeout:5000});
   await p.waitForSelector('.mapinfo');
   await p.screenshot({path:'private-trip/hazards.png'});
 }
 await p.locator('.wxslots button').nth(1).click();
 await p.waitForFunction(h=>document.querySelector('.pickers input[type=time]').value!==h,hour,{timeout:5000});
 await date.fill('2099-12-31');
 await p.waitForSelector('.conditions [role=alert]',{timeout:5000});
 await p.waitForSelector('.marker.meteo',{state:'detached',timeout:5000});
 await p.locator('.pickers button').click();
 await p.waitForSelector('.conditions .metrics',{timeout:5000});
 assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
 }finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
