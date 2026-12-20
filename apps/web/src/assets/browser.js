// Browser-only capabilities: dialog, coordinate inputs, optional storage and scrolling.
// Topcoat owns the active trip, time, direction, forecasts and recommendations.
(()=>{
  const id=name=>document.getElementById(name);
  const gps=id('gps'),form=id('locations'),remember=id('remember'),msg=id('storage-msg');
  const copy=form.dataset;
  const fields=[...gps.querySelectorAll('.coord')],choices=[...gps.querySelectorAll('select')];
  const defaults=fields.map(f=>f.defaultValue);
  const key='tnd.points.v1';
  function valid(value){
    return typeof value==='string'&&value.length<=50&&/^\s*\d+(?:\.\d+)?\s*,\s*\d+(?:\.\d+)?\s*$/.test(value)
      && +value.split(',')[0]<85 && +value.split(',')[1]<180;
  }
  function change(i){
    const f=fields[i];
    f.setCustomValidity(valid(f.value)?'':copy.invalid);
    choices[i].value=[...choices[i].options].some(o=>o.value===f.value)?f.value:'';
  }
  function set(pair){
    pair.forEach((value,i)=>{fields[i].value=value;change(i)});
    gps.dispatchEvent(new Event('recenter'));
  }
  function options(pair){
    choices.forEach(select=>{
      select.querySelectorAll('[data-personal]').forEach(o=>o.remove());
      pair.forEach((value,i)=>{
        if(defaults.includes(value))return;
        const option=new Option(i?copy.myEnd:copy.myStart,value);
        option.dataset.personal='';
        select.add(option);
      });
    });
  }
  function submit(pair){
    const control=id('points');
    control.value=pair.join('|')===defaults.join('|')?'':pair.join('|');
    id('label-route').textContent=control.value?copy.saved:'Terrassa　⇄　Barcelona';
    control.dispatchEvent(new Event('input',{bubbles:true}));
  }
  fields.forEach((field,i)=>{
    field.oninput=()=>change(i);
    choices[i].onchange=()=>{
      if(!choices[i].value){field.select();return}
      field.value=choices[i].value;
      change(i);
      gps.dispatchEvent(new Event('recenter'));
    };
  });
  id('flip').onclick=()=>set(fields.map(f=>f.value).reverse());
  id('reset-route').onclick=()=>{remember.checked=false;set(defaults)};
  id('forget').onclick=()=>{
    try{localStorage.removeItem(key)}
    catch{msg.textContent=copy.blocked;return}
    remember.checked=false;
    options([]);set(defaults);submit(defaults);
    msg.textContent=copy.deleted;
  };
  form.onsubmit=e=>{
    e.preventDefault();
    const pair=fields.map(f=>f.value.trim());
    if(!pair.every(valid))return;
    if(remember.checked){
      try{localStorage.setItem(key,JSON.stringify(pair));options(pair);set(pair)}
      catch{msg.textContent=copy.failed;return}
    }
    submit(pair);gps.close();
  };
  window.addEventListener('load',()=>{
    try{
      const saved=JSON.parse(localStorage.getItem(key));
      if(Array.isArray(saved)&&saved.length===2&&saved.every(valid)){
        options(saved);set(saved);remember.checked=true;submit(saved);
      }
    }catch{msg.textContent=copy.disabled;remember.disabled=true}
    if(typeof editPins==='function')editPins(gps,fields);
  });
  function carousel(){
    const row=document.querySelector('.track');
    if(!row)return;
    if(row._sync){row._sync();return}
    const container=row.closest('.strip');
    const left=container.querySelector('.earlier'),right=container.querySelector('.later');
    const base=()=>Number(row.dataset.first);
    const step=()=>row.firstElementChild?.getBoundingClientRect().width;
    const move=dir=>row.scrollBy({left:dir*step()*Math.max(1,Math.floor(row.clientWidth/step()/2)),behavior:matchMedia('(prefers-reduced-motion: reduce)').matches?'instant':'smooth'});
    left.onclick=()=>move(-1);
    right.onclick=()=>move(1);
    const update=()=>{
      if(!step())return;
      const a=base()+Math.max(0,Math.round(row.scrollLeft/step()));
      const b=Math.min(23,a+Math.round(row.clientWidth/step())-1);
      const text=String(a).padStart(2,'0')+(a===b?'':'–'+String(b).padStart(2,'0'))+' h';
      const range=container.querySelector('.range');
      if(range.textContent!==text)range.textContent=text;
      left.disabled=a===base();right.disabled=b===23;
    };
    let previousHour=-1,previousBase=-1;
    row.onscroll=update;
    row._sync=(resize=false)=>{
      const selected=+row.closest('.forecast').dataset.hour;
      if(!step())return;
      const visible=Math.round(row.clientWidth/step());
      const first=base()+Math.round(row.scrollLeft/step());
      resize=resize||previousBase!==base();
      previousBase=base();
      if(resize||previousHour!==selected){
        previousHour=selected;
        if(resize||selected<first||selected>=first+visible){
          const anchor=visible>=14&&selected>=6&&selected<=19?6:selected-2;
          const start=Math.max(0,anchor-base());
          row.scrollLeft=step()*start;
          requestAnimationFrame(()=>{
            if(row.isConnected&&previousHour===selected)row.scrollLeft=step()*start;
          });
        }
      }
      update();
    };
    const resize=new ResizeObserver(()=>{
      if(!row.isConnected){resize.disconnect();return}
      row._sync(true);
    });
    resize.observe(row);
  }
  new MutationObserver(carousel).observe(document.querySelector('main'),{childList:true,subtree:true,attributes:true,attributeFilter:['data-hour','data-first']});
  carousel();
})();
