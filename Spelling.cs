using System;
using System.IO;
using System.IO.Compression;
using System.Collections.Generic;
using System.Reflection;
using System.Text;
using System.Text.RegularExpressions;

internal sealed class Spelling {
    readonly Dictionary<string,byte> ranks = new Dictionary<string,byte>(960000, StringComparer.Ordinal);
    readonly Dictionary<string,string> known = new Dictionary<string,string>();
    readonly HashSet<string> slang = new HashSet<string>((
        "фиксить фиксит фиксим фиксите фиксил фиксят пзидец хукеов братан кенты кент кентов кентами кентам игрыч каеф ксго здарово joinin дотка дискордик кекв окейчик рофлишь рофлить стримчик хайпик охренеть сорянчик одмен админ кринжово видосик чуваки чатыч игруха игрухи тильт тильте каточка каточки керри керить катать aim csgo csgooo dota tarkov codex openai claude chatgpt roblox unreal rust steam pubg lmk wdym imho legit smth bcs cuz welp haha workin doin playin goin joinin chillin tryin кентяра воркает воркало воркают воркал воркать ворк ващ ваще чот чёто йоу броу афигеть ща шяс пасиба плз чекай чекни нормуль кайфово хай ахахаха лан лол рил плизз хах ахаха видосик видосы дискордик чатик сорри кек котэ спсибоо жиза хайп мда щас щя окей ботик челики треш трэш виндовс виндовз компу компе гпт нейронка прога прогу проги проге софт lolz yeah yeet tho ppl idc frfr tryna wat yall btw imma rn heyy thnx tbh wtf oml ngl dude bruh probs fam ya cud cuz thx бля блин ёмаё ёпта епта епт ёпт ёп ересь емае ёмае емаё капец пипец ппц писец пиздец жопа жесть "+
        "пж пжл пжлст плиз спс спасиб спасибки спок споки щас ща сча щяс щя щасик чё че чо чот чёт чота шо чево чаво "+
        "норм нормас харош хорош сорян забей неа ага аха ахах хахах рофл рофлю ржу лол кек кринж имба имхо чзх кароч кароче короч "+
        "тока ток када тож даж ваще вобще вапще здарова здаров дарова прив прев приветик окей пасиб сяб мб нз хз изи пон непон "+
        "комп клава клавас винда винду винде дискорд дискорде телега телегу телеге тг тд видос пруф чел братан инет афк крч оч канеш канешно "+
        "нах нахрена нафига фигня хрен хрень кста кст мб збс зашибись пох похер дичь парри катка катку gg wp lol lmao lmfao rofl idk wtf "+
        "wtff omg bruh bro btw rn tbh thx pls plz dunno imma wanna gonna gotta kinda lemme meh cuz ugh yall discord telegram yep nope ngl afk ttyl "+
        "damn darn wth ffs stfu fml af fr frfr tf omfg smh fk fck fuk fkn fkin fuq shiet sh1t bs gtfo mf mfs tho ayy haha hahah hehe xd xdd").Split(' '));
    static readonly Regex Strong = new Regex(
        @"ху[йиыяеёюлйн]|хер|хрен|хуле|хули|бл[яеэи]д|бля|блеа|блэт|блять|п[ие]зд|пз[дц]|пид[аоеыи]|педик|педр|г[ао]ндон|^м[ао]нд[ауыеёио]|муда|муд[еиоа]|мля|шлюх|суч|сук[аиуо]|с[цс]ук|сволоч|дроч|г[ао]вн|дерьм|говен|говён|залуп|долб[ао]|ссать|сра[ктнлч]|жоп|д[еи]бил|ублюд|мраз|бляд|порн|пипец|ппц|песец|писец|капец|поху|оху|аху|ниху|наху|[её]пт|ёб|(?:^|за|вы|про|от|на|под|раз|до|по|не|у|въ|объ|съ|пере|при|изъ|разъ|подъ|отъ|долбо|мозго|идио)еб|ебл[аиуоыяе]|ебуч|ебан|ебат|ебну|ебош|ебис|ебас|ебок|[её]п[ауы]|^трах|чмо|педар|педор|бл[еэ]т|сукк|ибать|ипать|пизж|пизд|гавно|мудил|шалав|дичь|ганд[ао]н|член|сучк|^фак$|фук|^fak$|fuck|fuc[kq]?|fck|fuk|fuq|phuck|sh[iy]t|shat|sht|b[iy]tch|bich|b1tch|asshole|arse|^ass(es)?$|dick|cunt|cock|bastard|piss|whore|slut|puss[yie]|damn|crap|bollock|wank|douche|twat|retard|prick|dumbass|badass|jackass|mofo|a[s]+hol|biatch|fkc|fuk|fku|fcu[kc]|motherf|bullsh|screw|bitch|fag|nigg|suck|^hell$|^kh?uy|blya|blja|pizd|suka|cyka|nahu|yeba|ebat|huy|hui|pidor",RegexOptions.CultureInvariant);
    static readonly Regex Repeated = new Regex(@"(.)\1{2,}");
    static readonly Regex Letters = new Regex(@"^(?:[а-яё]+|[a-z]+)$",RegexOptions.CultureInvariant);
    volatile HashSet<string> custom = new HashSet<string>();
    public void SetExceptions(string value) {
        custom = new HashSet<string>(Regex.Split(value.ToLowerInvariant(),@"[\s,;]+"));
    }
    public Spelling() {
        using(var stream=Assembly.GetExecutingAssembly().GetManifestResourceStream("words.gz"))
        using(var reader=new StreamReader(new GZipStream(stream,CompressionMode.Decompress),Encoding.UTF8)) {
            string s;
            while((s=reader.ReadLine())!=null) {
                string w=s.Substring(1);
                byte rank=(byte)(s[0]-33);
                ranks.Add(w,rank);
                if(rank<=63)Index(w,rank);
            }
        }
        foreach(string row in new[]{
            "осталось осталос", "типа типо", "такое ткаок ткаое такео таоке", "вышло вышл выщло вылшо","случилось слуичлось случолось случилос случилосьь",
            "именно имно именнно", "нужно нуно", "ладно лдно", "осталось осталсь","слово слво","чтобы тобы","слове слве",
            "работает рабоатт работат", "клавиатура клвиатра","интересный интереснй", "интересно интерсно",
            "говоришь говориш","идёшь идёш","делаешь делаеш","знаешь знаеш","будешь будеш","можешь можеш","думаешь думаеш","понимаешь понимаеш","пишешь пишеш","видишь видиш","скажешь скажеш","кажется кажетса","вообще ваобще",
            "не ен","фиксишь фиксишьи фиксиьш фиксиш фиксшиь","где гед гле гдк гдн", "мне мнее мнге мнн", "для длч дял длф", "что чтл чьо чоь чтп чтг", "это этл эьо эио",
            "тебе тееб етбе тебеь", "меня мняе мння", "тебя тбя тебч етбя", "себя сбя сбея",
            "могу магу мгоу", "тоже тожн тожк", "есть естб етсь", "дела делв дкла деоа", "был блы", "много мноог мнго",
            "будет будт бдует", "чтобы чтобв чтбы чтоби чтоба", "пока покв пкоа", "хочу хчу хочк", "можно мошна мжно",
            "хочешь хочеш", "сделай зделай","сделал зделал","сделала зделала","сделали зделали",
            "пожалуйста пожалустаа пажалуйсто пажалуста","ссылка сылка","ссылку сылку",
            "расскажи раскажи расказжи","рассказать расказать","сказать скзаать","писать писат писатб","напиши напиш",
            "здравствуй здраствуй","здравствуйте здраствуйте здрасвуйте здравстуйте здраствуите",
            "компьютер кампютер кампьютер компъютер","клавиатура кловиатура клавеатура","сообщение саобщение соообщение",
            "действительно дейсвительно","извиняюсь извеняюсь","нормально нармально",
            "ребята ребаят","спасибо спосиба спсибо спасиба спосибо","привет праивт приве првеит приветт превит",
            "кажется кажеться","вместе вмсте","никогда никагда","сразу срузу","нужно нужн",
            "the tge thw tye", "which wich whcih", "should shoud", "would woud", "could coud", "quick quik",
            "address adress addres adres","finally finaly","coming comming","error errror","answer anser anwser",
            "beautiful beatiful beautifull beutiful","tomorrow tommrow","already alredy","always allways","probably probly",
            "necessary neccessary necesary","happened happend","until untill","writing writting","believe beleive",
            "where whre","something somthing","through thruogh","grammar grammer","people peopel",
            "привет првиет привте пирвет привеет превет привеь прривет привеьт приветт првет привт привкт привнт приыет привеит",
            "спасибо спасбо спосибо спсибо спаисбо спасибл спасибоо спасбио спаибо",
            "пожалуйста пожалуста пожалуйсто пажалуйста пожайлуста пжалуйста пажалуста",
            "здравствуйте здраствуйте здравствуйтее здрасьтвуйте здравствуте здравстуйте",
            "хорошо хорашо харошо хоршо хрошо хороошо хорошоо",
            "сегодня севодня сегодян сегодна сегодння сигодня сегодя сгеодня",
            "сейчас сеичас сейчяс сейас сечас сйечас",
            "завтра завтро затвра завтпа заврта",
            "конечно конешно коненчо канечно", "извини извени","извините извените",
            "почему почемку почиму пачему почемц", "потому патому", "который каторый которыи",
            "работает рабоатет рабоает работет работаеь работаетт", "вообще вобше вообше воообще",
            "как кка", "что цто", "это эот", "приветствую привествую",
            "сделай сделаи сдлеай", "сделать сделатб сдеалть зделать",
            "помоги памоги", "клавиатура клавитура клавиатуар клавиаутра", "компьютер компютер комьютер",
            "программа програма прграмма", "программу програму прграмму", "сообщение сообшение соощение",
            "хочу хчоу", "когда кодга когад", "только толко тольок","нужно нужнл нужон",
            "ладно ладнл лално", "ничего ничгео", "снова сново",
            "дела длеа", "меня мняе мения", "очень оченб очнь", "больше болше",
            "просто просот прсото протсо", "можно мошно можнл мжоно", "потом потмо", "будет буедт",
            "how hwo","are aer","can cna","the teh hte thhe tthe thge", "and adn", "you yuo ypu youu", "your yuor", "with wiht wihth",
            "hello helo hlelo helllo hellp heloo helloo", "world wrold wolrd worlld worls",
            "because becuase becaus becasue becouse beacuse becase becuese", "friend freind frend", "friends freinds",
            "receive recieve recive", "received recieved", "thanks thnaks thansk thankss", "thank thnak",
            "tomorrow tommorow tommorrow tomorow", "separate seperate", "definitely definately definetly",
            "weird wierd", "please plese plaese pelase", "really realy relaly", "about abotu",
            "there tehre therre", "their thier", "would woudl", "could coudl", "should shoudl",
            "what waht whta", "this thsi tihs", "that taht thta", "from frmo", "just jsut",
            "sorry sory sorrry", "right rigth", "language langauge", "english englsih", "again agian", "people poeple",
            "different diffrent diferent", "computer comptuer computor", "keyboard keybaord", "message mesage messsage", "typing typign", "test tset tets"
        }) {var parts=row.Split(' '); for(int i=1;i<parts.Length;i++) known[parts[i]]=parts[0];}
        using(var reader=new StreamReader(Assembly.GetExecutingAssembly().GetManifestResourceStream("lexicon.txt"),Encoding.UTF8)){
            string line;
            while((line=reader.ReadLine())!=null) {
                if(line.StartsWith("#")||String.IsNullOrWhiteSpace(line))continue;
                var terms=line.ToLowerInvariant().Split(new[]{' ','\t'},StringSplitOptions.RemoveEmptyEntries);
                for(int i=1;i<terms.Length;i++){
                    if(terms[0]=="+")slang.Add(terms[i]);
                    else known[terms[i]]=terms[0];
                }
            }
        }
        // Only split known combinations. Never infer arbitrary breaks in names.
        foreach(string phrase in new[]{"мы вроде","они вроде","я вроде","ты вроде","в общем","в смысле","как будто","потому что","так как","для меня","у меня","у тебя","у нас","у вас","да не","ну да","ну ты","ну я","ну не","ну что","да ладно","всё равно","все равно","всё же","все же","что за","что ты","что я","что это","то есть","как ты","как дела","как так","как это","на самом","в принципе","на самом деле","до сих пор","без проблем","не знаю","не могу","не хочу","не понимаю","не понял","не поняла","не буду","не надо","не работает","не получается","не было","не будет","не очень","не так","не помню","не вижу","не нужно","не совсем","i have","i know","i think","i want","i need","you are","we are","we have","a lot","of the","in the","for the","to the","as well","thank you","how are","did you","do you","can you","is it","it was","and the","you know","you can","see you","let me","no way","my name"})
            known[phrase.Replace(" ","")]=phrase;
        foreach(string first in "я ты он она мы вы они".Split(' '))
            foreach(string next in "не уже ещё еще тоже бы же тут там так сейчас потом только ничего просто вроде думаю понял знаю хочу буду могу".Split(' ')) {
                string combined=first+next;
                byte frequency;
                if(!ranks.TryGetValue(combined,out frequency)||frequency>=64)known[combined]=first+" "+next;
            }
        known["яне"]="я не"; known["мвродве"]="мы вроде";known["мывродве"]="мы вроде";known["мвроде"]="мы вроде";
        known["янезнаю"]="я не знаю";known["янепонял"]="я не понял";known["янемогу"]="я не могу";
    }
    public bool IsException(string w){return custom.Contains(w);}
    bool Protected(string w) {return slang.Contains(w)||custom.Contains(w)||Strong.IsMatch(w);}
    // Use only the immediate left context. Keep valid words and user exclusions intact.
    static readonly Regex Subject=new Regex(@"(?:^|\s)(я|ты|он|мы|вы|они)(?: +(?:уже|ещё|еще|тоже|же|не|только|снова|опять|так|всё|все|всё-таки|теперь|вроде|наконец)){0,2} $",RegexOptions.CultureInvariant);
    public string FixAfter(string context,string word,out int prefix) {
        prefix=0;
        string w=word.ToLowerInvariant();
        if(Protected(w)||!Letters.IsMatch(w))return word;
        bool title=char.IsUpper(word[0]);
        if(word!=w&&(!title||word.Substring(1)!=w.Substring(1)))return word;
        string before=context.Replace('\u00a0',' ');
        string left=before.ToLowerInvariant();
        string result=null;
        if(w=="зап"&&Regex.IsMatch(left,@"(?:^|\s)(?:че|чё|что) $"))result="за";
        if(w=="сообщени") {
            if(Regex.IsMatch(left,@"(?:^|\s)(?:перейди|перейдите|зайди|зайдите|захожу|зашёл|зашел|зашла|зайти|перейти) вк? $")){
                result="сообщения";
                if(before.EndsWith("вк ",StringComparison.Ordinal)&&!custom.Contains("вк")&&context.EndsWith("вк ",StringComparison.Ordinal)&&!title){
                    prefix=3;
                    result="в "+result;
                }
            }else if(Regex.IsMatch(left,@"(?:^|\s)(?:в этом|в твоём|в твоем|в новом|в моём|в моем|в последнем) $"))result="сообщении";
            else if(Regex.IsMatch(left,@"(?:^|\s)(?:все|новые|мои|эти|твои|два|три|четыре|его|ваши) $"))result="сообщения";
            else result="сообщение";
        }
        if(w=="бюсервера"&&Regex.IsMatch(left,@"(?:^|\s)(?:сообщени[ея]|каналы|название|настройки|адрес|участники) $"))result="сервера";
        if(result==null&&(!ranks.ContainsKey(w)||ranks[w]==81)&&w.Length>=6&&w.EndsWith("л",StringComparison.Ordinal)){
            // "получиил" can arise from either doubling и or swapping the ending ли.
            string singular=Undouble(w);
            if(singular!=null&&singular.EndsWith("л",StringComparison.Ordinal)){
                Match m=Subject.Match(left);
                if(m.Success){
                    string subject=m.Groups[1].Value;
                    if(subject=="я"||subject=="ты"||subject=="он")result=singular;
                    else if(w.EndsWith("иил",StringComparison.Ordinal)&&ranks.ContainsKey(singular+"и"))result=singular+"и";
                }
            }
        }
        if(result==null)return Fix(word);
        if(Protected(result)||custom.Contains(result.Substring(result.LastIndexOf(' ')+1))){prefix=0;return word;}
        return title?char.ToUpperInvariant(result[0])+result.Substring(1):result;
    }
    string Undouble(string w){
        string found=null;
        for(int i=1;i<w.Length;i++){
            if(w[i]!=w[i-1])continue;
            string test=w.Remove(i,1);
            byte rank;
            if(!ranks.TryGetValue(test,out rank)||rank>61)continue;
            if(found!=null&&found!=test)return null;
            found=test;
        }
        return found;
    }
    // One keystroke arrived two positions early or late (abc -> bca or cab).
    string Shifted(string w){
        string found=null;
        for(int i=0;i+2<w.Length;i++){
            char a=w[i],b=w[i+1],c=w[i+2];
            if(a==b||b==c||a==c)continue;
            string head=w.Substring(0,i),tail=w.Substring(i+3);
            foreach(string test in new[]{head+b+c+a+tail,head+c+a+b+tail}){
                byte rank;
                if(!ranks.TryGetValue(test,out rank)||rank>58)continue;
                if(found!=null&&found!=test)return null;
                found=test;
            }
        }
        return found;
    }
    public string Fix(string input) {
        if(input==null||input.Length<2||input.Length>26)return input;
        string w=input.ToLowerInvariant();
        if(!Letters.IsMatch(w)||Protected(w))return input;
        bool title=char.IsUpper(input[0]);
        if(input!=w && (!title||input.Substring(1)!=w.Substring(1)))return input;
        string best;
        if(!known.TryGetValue(w,out best)) {
            if(w.Length<3||Repeated.IsMatch(w))return input;
            byte rank;
            bool exists=ranks.TryGetValue(w,out rank);
            if(exists && (rank<65||title))return input;
            best=Suggest(w,exists?rank:99);
            if((!exists||rank==81)&&w.Length>=7) {
                string form=RareForm(w,best==null);
                if(form!=null)best=form;
            }
        }
        if(best==null||Protected(best))return input;
        return title?char.ToUpperInvariant(best[0])+best.Substring(1):best;
    }
    // A transposition in a long, inflected word may fall outside the frequent-word trie.
    string RareForm(string w,bool allowMissing) {
        string found=null;
        byte rank;
        for(int i=0;i<w.Length-1;i++){
            if(w[i]==w[i+1])continue;
            string candidate=w.Substring(0,i)+w[i+1]+w[i]+w.Substring(i+2);
            if(!ranks.TryGetValue(candidate,out rank))continue;
            if(rank>75)continue;
            if(rank<=63||found!=null)return null;
            found=candidate;
        }
        if(found!=null||!allowMissing||w.Length<8)return found;
        string alphabet=w[0]<128?"abcdefghijklmnopqrstuvwxyz":"абвгдеёжзийклмнопрстуфхцчшщъыьэюя";
        for(int i=0;i<=w.Length;i++){
            foreach(char c in alphabet){
                if(i>0&&w[i-1]==c)continue;
                string candidate=w.Insert(i,c.ToString());
                if(!ranks.TryGetValue(candidate,out rank))continue;
                if(rank>75)continue;
                if(rank<64||found!=null)return null;
                found=candidate;
            }
        }
        return found;
    }
    // Compact character trie. Walk only prefixes within the edit budget.
    struct Node {internal int child,next; internal char c; internal byte rank; internal string word;}
    Node[] tree=new Node[400000];
    int used=2;
    int Child(int n,char c) {
        for(int p=tree[n].child;p!=0;p=tree[p].next) if(tree[p].c==c)return p;
        return 0;
    }
    void Index(string w,byte rank) {
        int n=w[0]<128?1:2;
        foreach(char c in w) {
            int p=Child(n,c);
            if(p==0) {
                if(++used==tree.Length)Array.Resize(ref tree,used*2);
                p=used;tree[p].c=c;tree[p].next=tree[n].child;tree[n].child=p;
            }
            n=p;
        }
        tree[n].word=w;tree[n].rank=rank;
    }
    static int Substitution(char a,char b) {
        const string rows="qwertyuiop   asdfghjkl    zxcvbnm      йцукенгшщзхъ фывапролджэ  ячсмитьбюё";
        int d=Math.Abs(rows.IndexOf(a)-rows.IndexOf(b));
        if(d==1||d==12||d==13||d==14)return 9;
        if(("ао".IndexOf(a)>=0&&"ао".IndexOf(b)>=0)||("еиё".IndexOf(a)>=0&&"еиё".IndexOf(b)>=0))return 11;
        return 16;
    }
    sealed class Query {
        internal string input,best;
        internal int score=1000,second=1000,original,limit;
        internal void Match(Node node,int cost,int edits) {
            if(node.word==null||edits==0)return;
            int len=input.Length;
            int rank=node.rank;
            if(edits==2 && (rank>54 || cost>22 || node.word.Length<6))return;
            if(len<=3&&(rank>39||cost>11)||len==4&&rank>48)return;
            if(original==81){
                if(edits!=1||rank>52||cost>12||len<5)return;
            }else if(original!=99 && (edits!=1||cost>8||original-rank<27))return;
            int value=rank+cost+(edits==2?10:0);
            if(value>limit)return;
            if(node.word==best){score=Math.Min(value,score);return;}
            if(value<score){second=score;score=value;best=node.word;}
            else if(value<second)second=value;
        }
    }
    void Walk(Query q,int node,int i,int left,int edits,int cost) {
        string w=q.input;
        if(left==0) {
            while(i<w.Length){node=Child(node,w[i++]);if(node==0)return;}
            q.Match(tree[node],cost,edits);
            return;
        }
        if(i==w.Length)q.Match(tree[node],cost,edits);
        else {
            int match=Child(node,w[i]);
            if(match!=0)Walk(q,match,i+1,left,edits,cost);
            if(i+1<w.Length && w[i]!=w[i+1]) {
                int p=Child(node,w[i+1]);
                if(p!=0 && (p=Child(p,w[i]))!=0)Walk(q,p,i+2,left-1,edits+1,cost+1);
            }
            bool dup=(i>0&&w[i-1]==w[i])||(i+1<w.Length&&w[i+1]==w[i]);
            Walk(q,node,i+1,left-1,edits+1,cost+(dup?5:12));
        }
        for(int p=tree[node].child;p!=0;p=tree[p].next) {
            char c=tree[p].c;
            if(i<w.Length&&c!=w[i])Walk(q,p,i+1,left-1,edits+1,cost+Substitution(c,w[i]));
            Walk(q,p,i,left-1,edits+1,cost+(i>0&&w[i-1]==c?7:10));
        }
    }
    string Suggest(string w,int original) {
        int n=w.Length;
        var q=new Query{input=w,original=original,limit=n==3?46:n==4?55:n==5?63:n==6?71:78};
        int root=w[0]<128?1:2;
        Walk(q,root,0,1,0,0);
        if(n>=6&&(original==99||original==81)){
            bool confident=q.best!=null&&q.second-q.score>=5;
            if(confident&&q.score-ranks[q.best]<=5)return q.best;
            string candidate=Shifted(w);
            if(candidate==null&&!confident)candidate=Undouble(w);
            if(candidate!=null)return candidate;
            if(q.best==null&&original==99)Walk(q,root,0,2,0,0);
        }
        return q.second-q.score>=(n==3?9:n==4?7:5)?q.best:null;
    }
}
