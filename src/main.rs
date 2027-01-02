use leptos::prelude::*;
use leptos_router::components::{Redirect, Router, Route, Routes};
use leptos_router::path;

#[component]
fn Uvod() -> impl IntoView {
            // 1. Stav: 0 => O projektu, 1 => Kontakt
            let (zalozka, set_zalozka) = signal(0_usize);

    view! {
                
    // 2. Navigační lišta
    <nav class="flex gap-6 border-b border-slate-200 dark:bg-emerald-900/50 dark:border-emerald-800/80 pb-3 mb-8">
     <button
       type="button"
        on:click=move |_| set_zalozka.set(0)
        class="cursor-pointer font-medium transition"
        class:text-blue-600=move || zalozka.get() == 0
        class:font-bold=move || zalozka.get() == 0
    >
    "O projektu"
    </button>

    <button
    type="button"
    on:click=move |_| set_zalozka.set(2)
    class="cursor-pointer font-medium transition"
    class:text-blue-600=move || zalozka.get() == 2
    class:font-bold=move || zalozka.get() == 2
    >
    "Kontakt"
    </button>


    <button
    type="button"
    on:click=move |_| set_zalozka.set(1)
    class="cursor-pointer font-medium transition"
    class:text-blue-600=move || zalozka.get() == 1 
    class:font-bold=move || zalozka.get() == 1
    >
    "Příběh"
    </button>
</nav>

// 3. Obsah podle zvolené položky v menu
    <main class="space-y-4 text-slate-700 dark:text-slate-300 leading-relaxed">

    <Show when=move || zalozka.get() == 0 >
        <h1 class="text-3xl font-bold text-slate-900 dark:text-white mb-4">"O projektu"</h1>
        <p>"Projekt je zaměřen na snahu o okamžitou léčbu mojí dcery Timey, která přes všechny
        doporučení lékařů "<strong>" NE"</strong>"dostává svoji léčbu, jelikož její matka je blázen. "</p>
    </Show>

    <Show when=move || zalozka.get() == 2 >
        <h1 class="text-3xl font-bold text-slate-900 dark:text-white mb-4">"Kontakt"</h1>
          <p>"jan.brinar(zavinac)gmail.com"</p>
       // <p>"Kontaktovat mě můžete na mé zdi vzkazů."</p>
    </Show>

    
    <Show when=move || zalozka.get() == 1 >
        <h1 class="text-3xl font-bold text-slate-900 dark:text-white mb-4">"Příběh"</h1>
        <p>"Long story short."</p>
        <p>"Náš příběh začal obyčejnou \"rýmičkou\". "</p>
        <p>"Vše začalo "<strong>" nenápadně"</strong>" během rodinné dovolené na sklonku léta 2024. Timea tehdy
        spala v rozkládací postýlce pod otevřeným oknem ubytovny v Belgii, kde během noci
        prochladla. Dostala horečku, kterou jsme jen obtížně dostávali pod kontrolu.
        Po návratu domů se život vrátil do normálu, ale Timejce se vracely projevy prodělané
        infekce. Tehdy jsem hodně pracoval a vzpomínám si, jak jsem po směně v Německu sháněl
        na benzínce večer polévku, protože dcera nechtěla nic pít."</p>
        <p>"Tehdy jí bylo necelého 1,5 roku"</p>
        <p>""<strong>"První hospitalizací v Plzni"</strong>" na podzim 2024 vrcholilo pro naši
        rodinu období nejistoty. Ošetřující lékařka, která měla tou dobou Timeu v péči vznesla
        podezření na infekci. S odstupem můžu říci, že oprávněně, jelikož dcery projevy vypadaly
        spíše na post-covidový syndrom. Dcera byla léčena na dětské klinice FN Plzeň a propuštěna
        byla už na revers její matky, hospitalizaci jsme však podstoupili všichni společně."</p>
        <p>""<strong>"Druhá"</strong>" hospitalizace v Plzni "<strong>"v říjnu 2024"</strong>" proběhla dramaticky. V momentě, kdy jsme se
        objevili s dcerou v nemocnici na Lochotíně, se nás ujala dětská revmatoložka Eva Skalická.
        Paní Skalická během krátkého vyšetření dceru prohlédla, podívala se na hybnost jejích rukou a krku
        a vznesla diagnózu"<strong>" juvenilní ideopatická artritida"</strong>". ŠOK. Byli jsme hospitalizováni, tentokrát
        však velmi krátce. Matka Timey už druhý den ráno podepsala revers. Následoval kolotoč dalších
        vyšetření a konzultací. Z našeho bytu se stala ústředna, kde se od rána do večera řešila nemoc,
        která určitě není tím, čím je. Pavla tehdy poprvé kontaktovala svojí novou právničku. Nechápal
        jsem, že jejím hlavním oponentem budu ve skutečnosti já sám. Čas ubíhal a my podávali léčbu,
        tedy metotrexát přes značný nesouhlas matky Timey. Z bytu v Přešticích jsem vycházel
        většinou večer a vracel se nad ránem v domnění, že dělám to nejlepší co můžu. Po pár týdnech mě
        však čekala děsivá sprcha. Pavla"<strong>" nechtěla"</strong>" dceru dál léčit metotrexátem. Chodili jsme na kontroly
        k doktorce Urbanové do Přeštic, ale nemohl jsem nic říct. Byl jsem zvyklý, že s autoritou jakým
        je doktor se nediskutuje. Situace zašla tak daleko, že Timea byla najednou bez léčby. Timea je
        bez léčby dodnes, dnes je 1.ledna 2027. " </p>

        <p>"Výše uvedené nemá sloužit jako výtka lékařům. Jen uvádím věci tak, jak proběhly. Také mi určitou
        dobu trvalo, než jsem se dokázal ozvat a říct MUDr. Urbanové pravdu. Byl to jeden z nejhorších momentů,
        jelikož jsem věděl, že jednám proti vůli Pavly. S Pavlou se ovšem nedalo domluvit a to platí dodnes."</p>
        <p>"V červnu 2025 jsem se rozhodl, že odejdu od rodiny na trvalo, abych mohl dceru léčit. Nikdo mi neřekl,
        jak to mám udělat. Neexistoval žádný návod. Všechno co dělám se snažím dělat v nejlepším zájmu dcery tak,
        aby dostávala svoji léčbu, na kterou má nárok - jde o léčbu biologickou. Bohužel se mi to příliš nedaří,
        jelikož nemám dceru ve své nepřetržité péči. Existuje mezi mnou a Pavlou pravomocný rozsudek, který péči
        upravuje podle naší dohody. Jelikož jsem však začal dceru léčit, Pavla odmítá nadále dceru vydávat. Tato
        situace trvá od konce listopadu roku 2026 v návaznosti na oznámení, že jsem dceři biologickou léčbu podal.
        Zanedlouho mě čeká další soudní stání, tedy Nový soudní rok, kde vznesu důležité podklady (důkazy), pro
        své tvrzení, že biologická léčba je pro dceru přínosná a prakticky jediná možná. Jde defacto o poslední
        naději v záchraně jejích kloubů."</p>
        
        


    </Show>
    </main>
        
    }
}
#[component]
fn Artritida() -> impl IntoView {
    view! {
    <article>
    // HLAVNÍ NADPIS
    <h2 class="text-3xl font-bold mb-4">"Juvenilní ideopatická artritida"</h2>

    <section class="mb-6">
        <h2 class="text-xl font-semibold mb-2">"Popis nemoci JIA"</h2>
        <p class="text-gray-700 leading-relaxed">
            "Dětské revma je onemocnění postihující klouby, ale také například oči. "
            "Tělo bojuje samo proti sobě, což se projevuje typickými obtížemi k nimž patří "
            "povšechenná ranní stuhlost, ochablost a únava, změna pohybových vzorců. "
            "Pokud se neléčí, tak dříve či později vede nemoc k trvalé invaliditě a i slepotě."
                                    
        </p>
    </section>
    <section class="mb-6">
        <h2 class="text-xl font-semibold mb-2">"Léčba"</h2>
    
            <ul >

                <li>Biologická léčba - nejmodernější, nejšetrnější způsob léčby.</li>
                <li>Kortikoidy - před cca 50 lety nebyla na tuto nemoc jiná léčba.</li>
                <li>Metotrexát (MTX) - může mít řadu nežádoucích účinků. </li>
            </ul>
    </section>
    <section class="mb-6">
        <h2 class="text-xl font-semibold mb-2">"Biologická léčba"</h2>
        <p> "Nejmodernější léčba, která je v současnosti v ČR i na světě. Jedná se o autoimunitní
        protilátky, které cílí přímo na tuto nemoc. Biologická léčba (cílená léčba) je bezpečná,
    bez nežádoucích účinků, ale je nákladná a musí být schválena zdravotní pojišťovnou."</p>

    <p> "Automaticky se nepředepisuje všem pacientům, protože je to léčba dlouhodobá a drahá.
        Zpravidla ji dostávají jen pacienti, kteří špatně reagují na metotrexát. Indikaci pro
    biologickou léčbu dostávají také zvláště závažné případy."</p>
    <p> "Z osobních zkušeností MUDr.
        Jany Homolkové vyplývá, že u 100 % dětských pacientů s indikovanou biologickou terapií
        došlo k výraznému zlepšení jejich zdravotního stavu (všechny autoimunitní onemocnění -
        Crohnova choroba, JIA, Ulcerozní colithis, atopický ekzém). "</p>
    </section>    
    </article>
    
    }
}

#[component]
fn Menu() -> impl IntoView {
    view! {
        <nav class="flex gap-6 border-b border-slate-200 dark:border-slate-800 pb-3 mb-8">
            <a href="/" class="font-medium hover:text-blue-600">"Úvod"</a>
            <a href="/artritida" class="font-medium hover:text-blue-600">"Artritida"</a>
            <a href="/kolena" class="font-medium hover:text-blue-600">"Kolena"</a>
        </nav>
    }
}

#[component]
fn Kolena() -> impl IntoView {
    view! {
     <article>
     <section>
        
        <h2 class="text-xl font-semibold mb-2">"Otoky kolen"</h2>
        <p> "Mezi nejvýraznější projevy nemoci patří od počátku otoky obou kolen. Postihly
        kolena naštěstí symetricky, jinak bys dnes dcera už nechodila. Otoky jsou tak mohutné,
        že brání normálnímu pohybu kloubu v celé své ose rotace - tím pádem si dcera nesedne
        do dřepu, snožmo přeskočí v 3,5 letech bačkoru. A to kvůli tomu, že se neléčí. Dcera
        celkem aktivně cvičí, nicméně fyzioterapie, která stojí tisíce korun měsíčně a kterou
        částečně hradím peněžně, nemá požadovaný efekt bez léčby jako takové. Kromě kolen
        jsou nemocí zasaženy další větší i menší klouby v těle Timey. "</p>
     </section>
     </article>
    }
}

#[component]
fn App() -> impl IntoView {
    view! {
        <Router>
            <div class="obal">
              <Menu />
                <main>
                  <Routes fallback=||view! { <Redirect path="/" /> }>
                    <Route path=path!("/") view=Uvod />
                    <Route path=path!("/artritida") view=Artritida />
                    <Route path=path!("/kolena") view=Kolena />
                  </Routes>
                </main>    
            </div>
        </Router>
    }
}

fn main() {
    mount_to_body(App);
}
