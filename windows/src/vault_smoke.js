// Test-only isolated profile; no real user data. Exercise actual WebView2 controls and host IPC.
(async()=>{
const pause=ms=>new Promise(r=>setTimeout(r,ms));
async function wait(test){for(let i=0;i<100;i++){if(test())return;await pause(100)}throw new Error('test timeout')}
const byText=(s)=>Array.from(document.querySelectorAll('#vaultBody button')).find(e=>e.textContent===s);
let stage='opening vault';const click=s=>{let b=byText(s);if(!b)throw Error('missing button');b.click()};
const fill=(id,value)=>{let e=document.getElementById(id);if(!e)throw Error('missing input');e.value=value};
try{
 document.getElementById('passwords').click();await wait(()=>document.getElementById('masterConfirm'));
 stage='creating vault';fill('masterPassword','Test only master passphrase 482');fill('masterConfirm','Test only master passphrase 482');click('Создать');
 stage='waiting for creation';await wait(()=>byText('+ Добавить'));click('+ Добавить');await wait(()=>document.getElementById('vault-title'));
 stage='saving entry';fill('vault-title','Test record');fill('vault-email','fixture@example.test');fill('vault-password','fixture-only-secret');fill('vault-notes','only test data');click('Сохранить');
 stage='waiting for saved entry';await wait(()=>byText('Test record'));click('Заблокировать');await wait(()=>byText('Открыть'));
 stage='wrong password';fill('masterPassword','incorrect answer');click('Открыть');await wait(()=>document.getElementById('vaultError')?.textContent?.includes('Неверный'));
 stage='unlocking saved vault';fill('masterPassword','Test only master passphrase 482');click('Открыть');await wait(()=>byText('Test record'));click('Test record');
 await wait(()=>document.getElementById('vault-password')?.value==='fixture-only-secret');
 if(document.getElementById('vault-password').type!=='password')throw Error('not masked');
 click('Показать пароль и заметку');if(document.getElementById('vault-password').type!=='text')throw Error('not revealed');
 click('Заблокировать');await wait(()=>byText('Открыть')&&!document.getElementById('vault-password'));
 send('vault_smoke_done');
}catch(e){send('vault_smoke_failed',stage+': '+e.message)}
})();
