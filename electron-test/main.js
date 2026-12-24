const {app,BrowserWindow}=require('electron')
const path=require('path')
app.setPath('userData',path.join(__dirname,'profile'))
const fs=require('fs')
const logfile=path.join(__dirname,'test.log')
const log=s=>fs.appendFileSync(logfile,s+'\n')
log('START')
const wait=ms=>new Promise(r=>setTimeout(r,ms))
const run=async()=>{
 const win=new BrowserWindow({width:630,height:330,title:'Пробел — тест Electron',autoHideMenuBar:true})
 const web=win.webContents
 const js=code=>web.executeJavaScript(code)
 await win.loadURL('data:text/html;charset=utf-8,'+encodeURIComponent('<meta charset=utf-8><title>Пробел — проверка редактора</title><input id=p type=password><textarea id=t></textarea><textarea id=d></textarea><div contenteditable=true role=textbox aria-multiline=true id=b style="white-space:pre-wrap"><p><br></p></div><div contenteditable=true id=c style="white-space:pre-wrap"><p><br></p></div>'))
 win.show();win.focus();web.focus()
 log('WINDOW '+win.getNativeWindowHandle().readUInt32LE(0))
 while(!fs.existsSync(logfile+'.ready'))await wait(15)
 let failures=0,steps=0
 const cases=[
  ['c','првиет провреить опчеатка типо нормально','привет проверить опечатка типа нормально'],
  ['b','can you serach for the adress adn the mesage','can you search for the address and the message'],
  ['t','завтра яне смогу приехать но упакую пордаок','завтра я не смогу приехать но упакую подарок'],
  ['d','мы хорошеем а зимня резина нужна','мы хорошеем а зимняя резина нужна'],
  ['p','првиет','првиет']
 ]
 for(const [field,phrase,expected] of cases){
  if(!win.isFocused())return app.exit(9)
  await js(field+'.focus()')
  await wait(160)
  const words=phrase.split(' ')
  for(const word of words){
   await web.insertText(word.trim()+' ')
   if(!steps)log('FOCUS '+win.isFocused());log('SPACE');steps++
   for(let j=0;j<90;j++){await wait(12);if(fs.readFileSync(logfile+'.ready','utf8')==String(steps))break}
   if(fs.readFileSync(logfile+'.ready','utf8')!=String(steps))return app.exit(9)
   await wait(steps==1?400:170)
  }
  await wait(340)
  const result=await js(field+(['t','p','d'].includes(field)?'.value':'.innerText'))
  log(field+' '+JSON.stringify(result))
  if(result.trim().replaceAll('\u00a0',' ')!==expected)failures++
 }
 log('errors='+failures)
 app.exit(failures)
}
setTimeout(()=>app.exit(20),21000)
app.whenReady().then(run).catch(e=>{log(String(e));app.exit(12)})
