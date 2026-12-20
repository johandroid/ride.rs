// Geometry and marker rendering only. Rust supplies all route and traffic data.
const maps = new Map();
const ui=document.body.dataset;
const locale={'NavigationControl.ZoomIn':ui.zoomIn,'NavigationControl.ZoomOut':ui.zoomOut,
  'Popup.Close':ui.close,'Map.Title':ui.map,'Map.ToggleFullScreen':ui.map};
const road = (kind,color,width,minzoom=0)=>({
  id:kind,type:'line',source:'osm',minzoom,filter:['==','kind',kind],
  paint:{'line-color':color,'line-width':['interpolate',['linear'],['zoom'],10,width,16,width*5]}
});
const style = {
  version:8,sources:{osm:{type:'geojson',data:location.origin+'/valles.geojson'}},
  layers:[
    {id:'base',type:'background',paint:{'background-color':'#142432'}},
    ...['park','water'].map(kind=>({id:kind,type:'fill',source:'osm',filter:['==','kind',kind],
      paint:{'fill-color':kind==='park'?'#193b38':'#28537a'}})),
    road('river','#29506a',0.8),road('coast','#4287a8',2),road('rail','#4d515b',0.65,11),
    road('street','#2b4051',0.6,10),road('artery','#435867',0.9),
    road('motorway','#738393',1.65)
  ]
};
function label(map,point,text,css) {
  const element=document.createElement('span');
  element.className=css;
  element.textContent=text;
  return new maplibregl.Marker({element}).setLngLat(point).addTo(map);
}
function places(map) {
  const labels=[];
  // Place names use local system fonts, without a remote glyph provider.
  function draw(){
    const used=new Set();
    const boxes=[];
    labels.splice(0).forEach(l=>l.remove());
    const features=map.querySourceFeatures('osm',{filter:['==','$type','Point']});
    for(const f of features){
      const {name,kind}=f.properties;
      if(used.has(name)||map.getZoom()<({city:9,town:11.4,village:13,suburb:14}[kind]??30))continue;
      const p=map.project(f.geometry.coordinates);
      const half=name.length*3.8;
      if(p.x<half||p.x+half>map.getContainer().clientWidth||boxes.some(b=>Math.abs(p.y-b.y)<19&&Math.abs(p.x-b.x)<b.half+half))continue;
      boxes.push({x:p.x,y:p.y,half});
      used.add(name);
      labels.push(label(map,f.geometry.coordinates,name,'place '+kind));
    }
  }
  map.on('idle',draw);
}
function traffic(map,trip,line){
  const pins=[];
  const popup=new maplibregl.Popup({maxWidth:'260px',offset:19});
  const returning=trip.dataset.direction==='return';
  label(map,line[0],returning?'B':'A','endpoint');
  label(map,line.at(-1),returning?'A':'B','endpoint');
  const controls=trip.querySelectorAll('[data-layer]');
  function filterLayers(){
    popup.remove();
    for(const input of controls){
      const layer=input.dataset.layer;
      for(const pin of pins)if(pin.el.classList.contains(layer))pin.el.hidden=!input.checked;
      if(layer==='meteo')map.setLayoutProperty('highlights','visibility',input.checked?'visible':'none');
    }
  }
  for(const input of controls)input.onchange=filterLayers;
  const expand=trip.querySelector('.expand');
  if(expand)expand.onclick=()=>{
    const atlas=expand.closest('.atlas');
    if(document.fullscreenElement)document.exitFullscreen();
    else if(atlas.requestFullscreen)atlas.requestFullscreen().catch(()=>atlas.classList.toggle('expanded'));
    else atlas.classList.toggle('expanded');
  };
  function addPin(button){
    const point=button.dataset.coord.split(',').map(Number);
    const show=()=>{
      const content=document.createElement('div');
      content.className='mapinfo';
      content.append(button.querySelector('span').cloneNode(true));
      const link=button.closest('.spot')?.querySelector('a');
      if(link)content.append(link.cloneNode(true));
      popup.setLngLat(point).setDOMContent(content).addTo(map);
    };
    button.onclick=()=>{
      button.closest('dialog')?.close();
      map.jumpTo({center:point,zoom:15});
      show();
      if(matchMedia('(max-width:800px)').matches)map.getContainer().scrollIntoView({block:'center'});
    };
    if(button.matches('.stop,.opposite'))return;
    const el=document.createElement('button');
    el.className=button.className.replace('poi','marker');
    el.append(button.querySelector('svg').cloneNode(true));
    el.setAttribute('aria-label',button.textContent.trim());
    el.addEventListener('click',e=>{e.stopPropagation();show()});
    pins.push({point,el,marker:new maplibregl.Marker({element:el}).setLngLat(point).addTo(map)});
  }

  const panel=trip.querySelector('.conditions')||document.querySelector('.conditions');
  map.addSource('weather',{type:'geojson',data:{type:'FeatureCollection',features:[]}});
  map.addLayer({id:'highlights',type:'line',source:'weather',paint:{
    'line-color':['get','colour'],'line-width':6,'line-opacity':0.97
  }});
  function renderWeather(){
    popup.remove();
    for(const pin of pins.splice(0))pin.marker.remove();
    trip.querySelectorAll('.poi:not(.meteo)').forEach(addPin);
    const features=[];
    for(const button of panel.querySelectorAll('.poi.meteo')){
      const [from,to]=button.dataset.span.split(',').map(Number);
      const colour=getComputedStyle(button).getPropertyValue('--pin').trim();
      features.push({type:'Feature',properties:{colour},geometry:{
        type:'LineString',coordinates:line.slice(from,to+1)
      }});
      addPin(button);
    }
    map.getSource('weather').setData({type:'FeatureCollection',features});
    filterLayers();
    separate();
  }
  // The Topcoat shard replaces weather entries when the departure changes.
  const updates=new MutationObserver(renderWeather);
  const reports=trip.querySelector('.reports');
  if(reports)updates.observe(reports,{subtree:true,childList:true,characterData:true,attributes:true,
    attributeFilter:['data-coord','href','data-span','data-hour','data-forecast']});
  if(!reports?.contains(panel))updates.observe(panel,{subtree:true,childList:true,characterData:true,attributes:true,
    attributeFilter:['data-hour','data-span','data-coord','data-forecast']});
  map.once('remove',()=>updates.disconnect());
  renderWeather();
  // Keep the true event coordinate for popups. Offset nearby badges at low zoom.
  function separate(){
    const occupied=[line[0],line.at(-1)].map(p=>map.project(p));
    for(const {point,marker,el} of pins){
      const xy=map.project(point);
      const offsets=[[0,0]];
      for(const d of [37,74,111])offsets.push([d,0],[-d,0],[0,d],[0,-d],[d,d],[-d,-d],[d,-d],[-d,d]);
      const [x,y]=offsets.find(([x,y])=>xy.x+x>=17&&xy.x+x<=map.getContainer().clientWidth-17&&
        xy.y+y>=17&&xy.y+y<=map.getContainer().clientHeight-17&&
        occupied.every(q=>Math.hypot(q.x-xy.x-x,q.y-xy.y-y)>35))||[0,0];
      marker.setOffset([x,y]);
      el.classList.toggle('offset',!!(x||y));
      occupied.push({x:xy.x+x,y:xy.y+y});
    }
  }
  map.on('moveend',separate);
  separate();
  function fit(){
    popup.remove();
    map.fitBounds(line.reduce((b,p)=>b.extend(p),new maplibregl.LngLatBounds()),{padding:48,duration:0});
  }
  trip.querySelector('.fit').onclick=fit;
  map.on('resize',fit);
  const size=new ResizeObserver(()=>map.resize());
  size.observe(map.getContainer());
  map.once('remove',()=>size.disconnect());
  fit();
}
function renderRoutes(el){
  const lines=JSON.parse(el.dataset.lines);
  // Topcoat reconciles the empty host on forecast changes. Keep MapLibre's
  // owned subtree (including WebGL context, pan and zoom) across those patches.
  const surface=document.createElement('div');
  surface.style.cssText='height:100%;width:100%;position:absolute;inset:0';
  el.style.position='relative';
  el.append(surface);
  const map=new maplibregl.Map({container:surface,style,locale,attributionControl:false});
  maps.set(el,map);
  map.addControl(new maplibregl.NavigationControl({showCompass:false}));
  map.addControl(new maplibregl.ScaleControl({unit:'metric'}));
  const trip=el.closest('.trip');
  function focus(i){
    const bounds=new maplibregl.LngLatBounds();
    for(const p of lines[i])bounds.extend(p);
    map.fitBounds(bounds,{padding:48,duration:0});
    lines.forEach((_,n)=>map.setPaintProperty('r'+n,'line-width',n===i?5:3));
    map.moveLayer('r'+i);
  }
  map.on('load',()=>{
    lines.forEach((coordinates,i)=>{
      map.addSource('r'+i,{type:'geojson',data:{type:'LineString',coordinates}});
      map.addLayer({id:'halo'+i,type:'line',source:'r'+i,paint:{'line-color':'#07171e','line-width':9}});
      map.addLayer({id:'r'+i,type:'line',source:'r'+i,
        paint:{'line-color':['#88efd1','#a2bcff','#e7afe9'][i]}});
      map.on('click','r'+i,()=>focus(i));
    });
    places(map);
    focus(0);
    if(trip)traffic(map,trip,lines[0]);
    else document.querySelectorAll('.choice').forEach(button=>button.onclick=()=>focus(+button.dataset.index));
  });
}
function syncMaps(){
  for(const [el,map] of maps)if(!el.isConnected||el.dataset.lines!==el._lines){maps.delete(el);map.remove()}
  document.querySelectorAll('.geo').forEach(el=>{
    if(!maps.has(el)){el._lines=el.dataset.lines;renderRoutes(el)}
    else if(!el.contains(maps.get(el).getContainer())){
      el.append(maps.get(el).getContainer());
      maps.get(el).resize();
    }
  });
}
new MutationObserver(syncMaps).observe(document.body,{subtree:true,childList:true,attributes:true,attributeFilter:['data-lines']});
syncMaps();

// MapLibre capability adapter. Coordinates stay in the form until submission.
function editPins(dialog,fields){
  let map;
  const markers=[];
  const radio=dialog.querySelectorAll('[name=pin]');
  const point=field=>field.value.split(',').map(Number).reverse();
  function write(i,p){
    fields[i].value=p.lat.toFixed(6)+', '+p.lng.toFixed(6);
    fields[i].dispatchEvent(new Event('input',{bubbles:true}));
  }
  function refresh(){
    if(!map)return;
    const bounds=new maplibregl.LngLatBounds();
    fields.forEach((f,i)=>{
      const p=point(f);
      if(!f.validity.valid||p.length!==2||!p.every(Number.isFinite)||Math.abs(p[1])>85)return;
      markers[i].setLngLat(p);
      bounds.extend(p);
    });
    if(!bounds.isEmpty())map.fitBounds(bounds,{padding:48,maxZoom:16,duration:0});
  }
  dialog.addEventListener('toggle',()=>{
    if(!dialog.open)return;
    if(!map){
      map=new maplibregl.Map({container:'pinmap',style,locale,attributionControl:false,center:[2.12,41.48],zoom:10});
      map.addControl(new maplibregl.NavigationControl({showCompass:false}));
      map.once('load',()=>places(map));
      fields.forEach((f,i)=>{
        const element=document.createElement('button');
        element.type='button';
        element.className='endpoint';
        element.textContent=i?'B':'A';
        const marker=new maplibregl.Marker({element,draggable:true}).setLngLat(point({value:f.defaultValue})).addTo(map);
        marker.on('dragend',()=>write(i,marker.getLngLat()));
        element.addEventListener('keydown',e=>{
          const delta={ArrowUp:[0,-4],ArrowDown:[0,4],ArrowRight:[4,0],ArrowLeft:[-4,0]}[e.key];
          if(!delta)return;
          e.preventDefault();
          const p=map.project(marker.getLngLat());
          write(i,map.unproject([p.x+delta[0],p.y+delta[1]]));
        });
        markers.push(marker);
        f.addEventListener('input',()=>{
          const p=point(f);
          if(f.validity.valid&&p.length===2&&p.every(Number.isFinite))marker.setLngLat(p);
        });
        f.addEventListener('change',refresh);
      });
      map.on('click',e=>write(radio[1].checked?1:0,e.lngLat));
    }
    map.resize();
    refresh();
  });
  dialog.addEventListener('recenter',refresh);
}
