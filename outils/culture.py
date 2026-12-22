# Génère donnees/culture.txt : culture générale en français (faits vérifiés).
import sys
L = []
def q(a, b): L.append(f"{a} = {b}")

# --- Pays : (de_forme, le_forme, capitale, continent, langue, monnaie)
pays = [
("de la france","la france","paris","en europe","le français","l'euro"),
("de l'allemagne","l'allemagne","berlin","en europe","l'allemand","l'euro"),
("de l'italie","l'italie","rome","en europe","l'italien","l'euro"),
("de l'espagne","l'espagne","madrid","en europe","l'espagnol","l'euro"),
("du portugal","le portugal","lisbonne","en europe","le portugais","l'euro"),
("de la belgique","la belgique","bruxelles","en europe","le néerlandais, le français et l'allemand","l'euro"),
("de la suisse","la suisse","berne","en europe","l'allemand, le français, l'italien et le romanche","le franc suisse"),
("des pays-bas","les pays-bas","amsterdam","en europe","le néerlandais","l'euro"),
("du royaume-uni","le royaume-uni","londres","en europe","l'anglais","la livre sterling"),
("de l'irlande","l'irlande","dublin","en europe","l'anglais et l'irlandais","l'euro"),
("de l'autriche","l'autriche","vienne","en europe","l'allemand","l'euro"),
("de la pologne","la pologne","varsovie","en europe","le polonais","le zloty"),
("de la grèce","la grèce","athènes","en europe","le grec","l'euro"),
("de la suède","la suède","stockholm","en europe","le suédois","la couronne suédoise"),
("de la norvège","la norvège","oslo","en europe","le norvégien","la couronne norvégienne"),
("du danemark","le danemark","copenhague","en europe","le danois","la couronne danoise"),
("de la finlande","la finlande","helsinki","en europe","le finnois et le suédois","l'euro"),
("de la russie","la russie","moscou","en europe et en asie","le russe","le rouble"),
("de l'ukraine","l'ukraine","kiev","en europe","l'ukrainien","la hryvnia"),
("de la roumanie","la roumanie","bucarest","en europe","le roumain","le leu"),
("de la hongrie","la hongrie","budapest","en europe","le hongrois","le forint"),
("de la tchéquie","la tchéquie","prague","en europe","le tchèque","la couronne tchèque"),
("de la croatie","la croatie","zagreb","en europe","le croate","l'euro"),
("de la bulgarie","la bulgarie","sofia","en europe","le bulgare",None),
("de la serbie","la serbie","belgrade","en europe","le serbe","le dinar serbe"),
("de l'islande","l'islande","reykjavik","en europe","l'islandais","la couronne islandaise"),
("du luxembourg","le luxembourg","luxembourg","en europe","le luxembourgeois, le français et l'allemand","l'euro"),
("de la turquie","la turquie","ankara","en europe et en asie","le turc","la livre turque"),
("de l'égypte","l'égypte","le caire","en afrique","l'arabe","la livre égyptienne"),
("du maroc","le maroc","rabat","en afrique","l'arabe et le berbère","le dirham"),
("de l'algérie","l'algérie","alger","en afrique","l'arabe et le berbère","le dinar algérien"),
("de la tunisie","la tunisie","tunis","en afrique","l'arabe","le dinar tunisien"),
("du sénégal","le sénégal","dakar","en afrique","le français et le wolof",None),
("du mali","le mali","bamako","en afrique","le bambara et d'autres langues nationales",None),
("du nigeria","le nigeria","abuja","en afrique","l'anglais","le naira"),
("du kenya","le kenya","nairobi","en afrique","le swahili et l'anglais","le shilling kényan"),
("de l'éthiopie","l'éthiopie","addis-abeba","en afrique","l'amharique","le birr"),
("du cameroun","le cameroun","yaoundé","en afrique","le français et l'anglais",None),
("de madagascar","madagascar","antananarivo","en afrique","le malgache et le français","l'ariary"),
("de l'afrique du sud","l'afrique du sud","pretoria","en afrique","onze langues officielles, dont l'anglais et le zoulou","le rand"),
("de la chine","la chine","pékin","en asie","le chinois mandarin","le yuan"),
("du japon","le japon","tokyo","en asie","le japonais","le yen"),
("de la corée du sud","la corée du sud","séoul","en asie","le coréen","le won"),
("de l'inde","l'inde","new delhi","en asie","l'hindi, l'anglais et beaucoup d'autres langues","la roupie indienne"),
("du pakistan","le pakistan","islamabad","en asie","l'ourdou et l'anglais","la roupie pakistanaise"),
("de l'iran","l'iran","téhéran","en asie","le persan","le rial"),
("de l'irak","l'irak","bagdad","en asie","l'arabe et le kurde","le dinar irakien"),
("de l'arabie saoudite","l'arabie saoudite","riyad","en asie","l'arabe","le riyal"),
("du liban","le liban","beyrouth","en asie","l'arabe","la livre libanaise"),
("de la syrie","la syrie","damas","en asie","l'arabe","la livre syrienne"),
("de la jordanie","la jordanie","amman","en asie","l'arabe","le dinar jordanien"),
("du qatar","le qatar","doha","en asie","l'arabe","le riyal qatari"),
("de l'afghanistan","l'afghanistan","kaboul","en asie","le pachto et le dari","l'afghani"),
("du népal","le népal","katmandou","en asie","le népalais","la roupie népalaise"),
("de la mongolie","la mongolie","oulan-bator","en asie","le mongol","le tugrik"),
("de la thaïlande","la thaïlande","bangkok","en asie","le thaï","le baht"),
("du vietnam","le vietnam","hanoï","en asie","le vietnamien","le dong"),
("des philippines","les philippines","manille","en asie","le filipino et l'anglais","le peso philippin"),
("de l'australie","l'australie","canberra","en océanie","l'anglais","le dollar australien"),
("de la nouvelle-zélande","la nouvelle-zélande","wellington","en océanie","l'anglais et le maori","le dollar néo-zélandais"),
("du canada","le canada","ottawa","en amérique du nord","l'anglais et le français","le dollar canadien"),
("des états-unis","les états-unis","washington","en amérique du nord","l'anglais","le dollar américain"),
("du mexique","le mexique","mexico","en amérique du nord","l'espagnol","le peso mexicain"),
("de cuba","cuba","la havane","en amérique du nord, dans les caraïbes","l'espagnol","le peso cubain"),
("du brésil","le brésil","brasilia","en amérique du sud","le portugais","le réal"),
("de l'argentine","l'argentine","buenos aires","en amérique du sud","l'espagnol","le peso argentin"),
("du chili","le chili","santiago","en amérique du sud","l'espagnol","le peso chilien"),
("du pérou","le pérou","lima","en amérique du sud","l'espagnol et le quechua","le sol"),
("de la colombie","la colombie","bogota","en amérique du sud","l'espagnol","le peso colombien"),
("du venezuela","le venezuela","caracas","en amérique du sud","l'espagnol","le bolivar"),
]
for de, le, cap, cont, langue, monnaie in pays:
    q(f"quelle est la capitale {de} ?", f"la capitale {de} est {cap}.")
    q(f"{cap} est la capitale de quel pays ?", f"{cap} est la capitale {de}.")
    pl = le.startswith("les ")
    q(f"où se trouve{'nt' if pl else ''} {le} ?", f"{le} se trouve{'nt' if pl else ''} {cont}.")
    q(f"quelle langue parle-t-on {('en ' + le.split(' ',1)[1]) if False else 'dans le pays ' + de.replace('de la ','').replace('du ','').replace('des ','').replace(chr(39),' ').replace('de ','').replace('l ','')} ?", f"{le}, on parle {langue}.") if False else None
    if " et " in langue or "langues" in langue:
        q(f"quelles sont les langues {de} ?", f"les langues {de} sont {langue}.")
        q(f"quelle est la langue {de} ?", f"on y parle {langue}.")
    else:
        q(f"quelle est la langue {de} ?", f"la langue {de} est {langue}.")
    if monnaie:
        q(f"quelle est la monnaie {de} ?", f"la monnaie {de} est {monnaie}.")

# --- Géographie
for a,b in [
("quel est le plus long fleuve de france ?","le plus long fleuve de france est la loire."),
("quel fleuve traverse paris ?","la seine traverse paris."),
("quel fleuve traverse londres ?","la tamise traverse londres."),
("quel fleuve traverse rome ?","le tibre traverse rome."),
("quel fleuve traverse le caire ?","le nil traverse le caire."),
("quel fleuve traverse lyon ?","le rhône et la saône traversent lyon."),
("quelle est la plus haute montagne du monde ?","la plus haute montagne du monde est l'everest, environ 8 849 mètres."),
("quelle est la plus haute montagne de france ?","la plus haute montagne de france est le mont blanc, environ 4 800 mètres."),
("quel est le plus grand océan ?","le plus grand océan est l'océan pacifique."),
("combien y a-t-il d'océans ?","on compte cinq océans : pacifique, atlantique, indien, arctique et austral."),
("quel est le plus grand désert chaud ?","le plus grand désert chaud est le sahara."),
("quel est le plus long fleuve du monde ?","le nil ou l'amazone, selon la façon de mesurer."),
("quel est le plus grand pays du monde ?","le plus grand pays du monde est la russie."),
("quel est le pays le plus peuplé ?","le pays le plus peuplé est l'inde, devant la chine."),
("quels sont les continents ?","l'europe, l'afrique, l'asie, l'amérique, l'océanie et l'antarctique."),
("quelle mer borde le sud de la france ?","la mer méditerranée borde le sud de la france."),
("quel océan borde l'ouest de la france ?","l'océan atlantique borde l'ouest de la france."),
("combien d'habitants en france ?","la france compte environ 68 millions d'habitants."),
("combien de régions en france métropolitaine ?","la france métropolitaine compte treize régions."),
("quelle chaîne de montagnes sépare la france et l'espagne ?","les pyrénées séparent la france et l'espagne."),
("où se trouvent les alpes ?","les alpes se trouvent en europe, notamment en france, en suisse, en italie et en autriche."),
("quelle est la plus grande île du monde ?","la plus grande île du monde est le groenland."),
("quelle est la plus grande ville de france ?","la plus grande ville de france est paris."),
("où se trouve la tour eiffel ?","la tour eiffel se trouve à paris."),
("où se trouve le colisée ?","le colisée se trouve à rome."),
("où se trouve la statue de la liberté ?","la statue de la liberté se trouve à new york."),
("où se trouvent les pyramides de gizeh ?","les pyramides de gizeh se trouvent en égypte."),
("où se trouve la grande muraille ?","la grande muraille se trouve en chine."),
("où se trouve big ben ?","big ben se trouve à londres."),
("où se trouve la sagrada familia ?","la sagrada familia se trouve à barcelone."),
("où se trouve le machu picchu ?","le machu picchu se trouve au pérou."),
("où se trouve le taj mahal ?","le taj mahal se trouve en inde."),
]: q(a,b)

# --- Astronomie
for a,b in [
("combien de planètes dans le système solaire ?","il y a huit planètes dans le système solaire."),
("quelles sont les planètes du système solaire ?","mercure, vénus, la terre, mars, jupiter, saturne, uranus et neptune."),
("quelle est la plus grande planète ?","la plus grande planète est jupiter."),
("quelle est la plus petite planète ?","la plus petite planète est mercure."),
("quelle planète est la plus proche du soleil ?","mercure est la planète la plus proche du soleil."),
("quelle planète est la plus éloignée du soleil ?","neptune est la planète la plus éloignée du soleil."),
("quelle est la planète la plus chaude ?","vénus est la planète la plus chaude."),
("quelle planète est appelée la planète rouge ?","mars est appelée la planète rouge."),
("quelle planète a de grands anneaux ?","saturne a de grands anneaux."),
("sur quelle planète vivons-nous ?","nous vivons sur la terre."),
("quelle est l'étoile la plus proche de la terre ?","l'étoile la plus proche de la terre est le soleil."),
("comment s'appelle notre galaxie ?","notre galaxie s'appelle la voie lactée."),
("combien de temps met la terre pour tourner autour du soleil ?","la terre met environ 365 jours, soit un an."),
("combien de temps met la terre pour tourner sur elle-même ?","la terre tourne sur elle-même en environ 24 heures."),
("qui a marché le premier sur la lune ?","neil armstrong, en 1969."),
("combien de lunes a la terre ?","la terre a une seule lune."),
("qu'est-ce qu'un trou noir ?","un trou noir est une région où la gravité est si forte que même la lumière ne peut pas s'échapper."),
("qu'est-ce qu'une étoile ?","une étoile est une boule de gaz très chaud qui produit de la lumière."),
("qu'est-ce qu'une galaxie ?","une galaxie est un immense ensemble d'étoiles, de gaz et de poussière."),
("qu'est-ce qu'une éclipse ?","une éclipse se produit quand un astre en cache un autre, comme la lune devant le soleil."),
("qu'est-ce qui provoque les marées ?","les marées sont surtout provoquées par l'attraction de la lune."),
("quel âge a l'univers ?","l'univers a environ 13,8 milliards d'années."),
("quel âge a la terre ?","la terre a environ 4,5 milliards d'années."),
]: q(a,b)

# --- Sciences
for a,b in [
("quelle est la formule de l'eau ?","la formule de l'eau est h2o."),
("à quelle température l'eau bout-elle ?","l'eau bout à 100 degrés au niveau de la mer."),
("à quelle température l'eau gèle-t-elle ?","l'eau gèle à 0 degré."),
("quel gaz respirons-nous ?","nous avons besoin d'oxygène pour respirer."),
("quel gaz les plantes absorbent-elles ?","les plantes absorbent du dioxyde de carbone."),
("quel gaz les plantes rejettent-elles ?","les plantes rejettent de l'oxygène."),
("quelle est la vitesse de la lumière ?","la lumière va à environ 300 000 kilomètres par seconde."),
("qui a découvert la gravitation ?","isaac newton a décrit la gravitation universelle."),
("qui a inventé la théorie de la relativité ?","albert einstein a formulé la théorie de la relativité."),
("qui a découvert la pénicilline ?","alexander fleming a découvert la pénicilline en 1928."),
("qui a découvert la radioactivité ?","henri becquerel l'a découverte en 1896, puis pierre et marie curie l'ont étudiée."),
("qui était marie curie ?","marie curie était une physicienne et chimiste, deux fois prix nobel."),
("qui a inventé le téléphone ?","alexander graham bell a breveté le téléphone en 1876."),
("qui a inventé l'ampoule électrique ?","thomas edison a mis au point l'ampoule à incandescence en 1879."),
("qui a inventé l'imprimerie ?","gutenberg a inventé l'imprimerie vers 1450."),
("qui a inventé le vaccin contre la rage ?","louis pasteur, en 1885."),
("qui a proposé la théorie de l'évolution ?","charles darwin a proposé la théorie de l'évolution."),
("qui a créé le tableau périodique ?","dmitri mendeleïev a créé le tableau périodique."),
("qui a inventé l'avion ?","les frères wright ont fait voler le premier avion motorisé en 1903."),
("qui a inventé le cinéma ?","les frères lumière ont inventé le cinématographe en 1895."),
("qui a inventé la machine à vapeur ?","james watt a beaucoup amélioré la machine à vapeur."),
("qui a dit que la terre tourne autour du soleil ?","nicolas copernic, puis galilée l'a défendu."),
("qu'est-ce que l'adn ?","l'adn est la molécule qui porte l'information génétique."),
("qu'est-ce qu'un atome ?","un atome est la plus petite partie d'un élément chimique."),
("qu'est-ce qu'une cellule ?","la cellule est la plus petite unité du vivant."),
("qu'est-ce que la photosynthèse ?","la photosynthèse permet aux plantes de fabriquer leur nourriture avec la lumière."),
("qu'est-ce que la gravité ?","la gravité est la force qui attire les objets les uns vers les autres."),
("qu'est-ce qu'un virus ?","un virus est un minuscule agent infectieux qui se multiplie dans les cellules."),
("qu'est-ce qu'une bactérie ?","une bactérie est un être vivant formé d'une seule cellule."),
("qu'est-ce que l'électricité ?","l'électricité est un mouvement de charges électriques."),
("qu'est-ce qu'un aimant ?","un aimant est un objet qui attire le fer."),
("qu'est-ce qu'un volcan ?","un volcan est une montagne d'où sort de la lave."),
("qu'est-ce qu'un séisme ?","un séisme est un tremblement de terre."),
("qu'est-ce que le climat ?","le climat est le temps qu'il fait en moyenne sur de longues années."),
("qu'est-ce que l'énergie solaire ?","l'énergie solaire est l'énergie produite grâce à la lumière du soleil."),
("quel est l'élément le plus léger ?","l'élément le plus léger est l'hydrogène."),
("de quoi est composé le sel de cuisine ?","le sel de cuisine est du chlorure de sodium."),
("combien d'os chez un adulte ?","un adulte a 206 os."),
("quel organe pompe le sang ?","le cœur pompe le sang."),
("quel est le plus grand organe du corps ?","le plus grand organe du corps est la peau."),
("à quoi servent les poumons ?","les poumons servent à respirer."),
("combien de chromosomes a un humain ?","un humain a 46 chromosomes."),
("combien de neurones dans le cerveau humain ?","le cerveau humain contient environ 86 milliards de neurones."),
("qu'est-ce qu'une synapse ?","une synapse est la jonction entre deux neurones."),
("combien de dents a un adulte ?","un adulte a 32 dents."),
("quels sont les cinq sens ?","la vue, l'ouïe, l'odorat, le goût et le toucher."),
]: q(a,b)
for el, sym in [("l'or","au"),("le fer","fe"),("l'argent","ag"),("l'oxygène","o"),("l'hydrogène","h"),("le carbone","c"),("l'azote","n"),("le sodium","na"),("le potassium","k"),("le calcium","ca"),("le cuivre","cu"),("le plomb","pb"),("le mercure","hg"),("l'hélium","he"),("l'uranium","u"),("le chlore","cl"),("le soufre","s"),("le zinc","zn")]:
    q(f"quel est le symbole chimique de {el} ?", f"le symbole chimique de {el} est {sym}.")

# --- Mathématiques
for a in range(2, 11):
    for b in range(2, 11):
        q(f"combien font {a} fois {b} ?", f"{a} fois {b} font {a*b}.")
for a, b in [(1,1),(2,2),(3,3),(5,5),(10,10),(7,3),(8,4),(9,6),(12,8),(15,5),(20,30),(25,25),(50,50),(100,100)]:
    q(f"combien font {a} plus {b} ?", f"{a} plus {b} font {a+b}.")
for a, b in [(10,3),(9,4),(20,5),(100,1),(15,7),(50,20)]:
    q(f"combien font {a} moins {b} ?", f"{a} moins {b} font {a-b}.")
for forme, n in [("un triangle",3),("un carré",4),("un rectangle",4),("un pentagone",5),("un hexagone",6),("un octogone",8)]:
    q(f"combien de côtés a {forme} ?", f"{forme} a {n} côtés.")
for a,b in [
("combien de degrés dans un cercle ?","un cercle fait 360 degrés."),
("que vaut pi ?","pi vaut environ trois virgule quatorze."),
("combien de minutes dans une heure ?","il y a 60 minutes dans une heure."),
("combien de secondes dans une minute ?","il y a 60 secondes dans une minute."),
("combien d'heures dans une journée ?","il y a 24 heures dans une journée."),
("combien de jours dans une année ?","il y a 365 jours dans une année, et 366 les années bissextiles."),
("combien de jours en février ?","février a 28 jours, ou 29 les années bissextiles."),
("combien de semaines dans une année ?","il y a 52 semaines dans une année."),
("combien de centimètres dans un mètre ?","il y a 100 centimètres dans un mètre."),
("combien de mètres dans un kilomètre ?","il y a 1000 mètres dans un kilomètre."),
("combien de grammes dans un kilo ?","il y a 1000 grammes dans un kilo."),
("qu'est-ce qu'un nombre premier ?","un nombre premier n'est divisible que par 1 et par lui-même."),
("quels sont les premiers nombres premiers ?","2, 3, 5, 7, 11, 13, 17, 19, 23 et 29."),
("quelle est la racine carrée de 9 ?","la racine carrée de 9 est 3."),
("quelle est la racine carrée de 16 ?","la racine carrée de 16 est 4."),
("quelle est la racine carrée de 100 ?","la racine carrée de 100 est 10."),
("qui était pythagore ?","pythagore était un mathématicien grec connu pour son théorème."),
("que dit le théorème de pythagore ?","dans un triangle rectangle, le carré de l'hypoténuse est égal à la somme des carrés des deux autres côtés."),
]: q(a,b)

# --- Histoire
for a,b in [
("en quelle année a eu lieu la prise de la bastille ?","la prise de la bastille a eu lieu le 14 juillet 1789."),
("quand a commencé la révolution française ?","la révolution française a commencé en 1789."),
("en quelle année christophe colomb a-t-il atteint l'amérique ?","christophe colomb a atteint l'amérique en 1492."),
("quand a commencé la première guerre mondiale ?","la première guerre mondiale a commencé en 1914."),
("quand s'est terminée la première guerre mondiale ?","la première guerre mondiale s'est terminée en 1918."),
("quand a commencé la seconde guerre mondiale ?","la seconde guerre mondiale a commencé en 1939."),
("quand s'est terminée la seconde guerre mondiale ?","la seconde guerre mondiale s'est terminée en 1945."),
("quand est tombé le mur de berlin ?","le mur de berlin est tombé en 1989."),
("en quelle année l'homme a-t-il marché sur la lune ?","l'homme a marché sur la lune en 1969."),
("quand charlemagne a-t-il été couronné empereur ?","charlemagne a été couronné empereur en l'an 800."),
("quand a eu lieu la bataille de waterloo ?","la bataille de waterloo a eu lieu en 1815."),
("quand napoléon a-t-il été sacré empereur ?","napoléon a été sacré empereur en 1804."),
("quand louis xvi a-t-il été exécuté ?","louis xvi a été exécuté en 1793."),
("quand les états-unis sont-ils devenus indépendants ?","les états-unis ont déclaré leur indépendance en 1776."),
("quand la tour eiffel a-t-elle été construite ?","la tour eiffel a été construite pour l'exposition universelle de 1889."),
("qui a construit la tour eiffel ?","l'entreprise de gustave eiffel a construit la tour eiffel."),
("qui était napoléon ?","napoléon bonaparte était un général devenu empereur des français."),
("qui était jeanne d'arc ?","jeanne d'arc était une héroïne française de la guerre de cent ans."),
("qui était le roi soleil ?","le roi soleil était louis xiv."),
("qui était charlemagne ?","charlemagne était un roi des francs devenu empereur en l'an 800."),
("qui était jules césar ?","jules césar était un général et homme politique romain."),
("qui était cléopâtre ?","cléopâtre était la dernière reine d'égypte ancienne."),
("qui était le premier président des états-unis ?","le premier président des états-unis était george washington."),
("qui était le général de gaulle ?","charles de gaulle était le chef de la france libre puis président de la république."),
("qui a écrit la déclaration des droits de l'homme ?","l'assemblée nationale l'a adoptée en 1789."),
("qu'est-ce que la préhistoire ?","la préhistoire est la période avant l'invention de l'écriture."),
("quand a été inventée l'écriture ?","l'écriture a été inventée vers 3300 avant notre ère, en mésopotamie."),
("qui étaient les pharaons ?","les pharaons étaient les rois de l'égypte ancienne."),
("qu'est-ce que la renaissance ?","la renaissance est une période de renouveau des arts et des sciences en europe, aux quinzième et seizième siècles."),
("qu'est-ce que la démocratie ?","la démocratie est un régime où le pouvoir appartient au peuple."),
]: q(a,b)

# --- Arts
oeuvres = [
("la joconde","peint","léonard de vinci"),("les tournesols","peint","vincent van gogh"),
("la nuit étoilée","peint","vincent van gogh"),("guernica","peint","pablo picasso"),
("les nymphéas","peint","claude monet"),("la naissance de vénus","peint","sandro botticelli"),
("la jeune fille à la perle","peint","johannes vermeer"),("le cri","peint","edvard munch"),
("la liberté guidant le peuple","peint","eugène delacroix"),("le penseur","sculpté","auguste rodin"),
("le plafond de la chapelle sixtine","peint","michel-ange"),("le david","sculpté","michel-ange"),
]
for o, v, a in oeuvres:
    q(f"qui a {v} {o} ?", f"{o} a été {v}{'e' if o.startswith('la ') else ('s' if o.startswith('les ') else '')} par {a}.")
livres = [
("les misérables","victor hugo"),("notre-dame de paris","victor hugo"),("le petit prince","antoine de saint-exupéry"),
("les trois mousquetaires","alexandre dumas"),("le comte de monte-cristo","alexandre dumas"),
("vingt mille lieues sous les mers","jules verne"),("le tour du monde en quatre-vingts jours","jules verne"),
("madame bovary","gustave flaubert"),("germinal","émile zola"),("l'étranger","albert camus"),
("candide","voltaire"),("les fleurs du mal","charles baudelaire"),("roméo et juliette","william shakespeare"),
("hamlet","william shakespeare"),("don quichotte","miguel de cervantès"),("tartuffe","molière"),
("le malade imaginaire","molière"),("les fables","jean de la fontaine"),("à la recherche du temps perdu","marcel proust"),
("1984","george orwell"),("harry potter","j. k. rowling"),("le seigneur des anneaux","j. r. r. tolkien"),
("guerre et paix","léon tolstoï"),("l'odyssée","homère"),("le rouge et le noir","stendhal"),
("cyrano de bergerac","edmond rostand"),("les contemplations","victor hugo"),("bel-ami","guy de maupassant"),
]
for t, a in livres:
    q(f"qui a écrit {t} ?", f"{t} a été écrit par {a}.")
    q(f"qu'a écrit {a} ?", None) if False else None
for a,b in [
("qui a composé la cinquième symphonie ?","ludwig van beethoven a composé la cinquième symphonie."),
("qui a composé la flûte enchantée ?","wolfgang amadeus mozart a composé la flûte enchantée."),
("qui a composé les quatre saisons ?","antonio vivaldi a composé les quatre saisons."),
("qui a composé le boléro ?","maurice ravel a composé le boléro."),
("qui a composé clair de lune ?","claude debussy a composé clair de lune."),
("qui a composé la marseillaise ?","rouget de lisle a composé la marseillaise en 1792."),
("qui était mozart ?","mozart était un compositeur autrichien du dix-huitième siècle."),
("qui était victor hugo ?","victor hugo était un grand écrivain français du dix-neuvième siècle."),
("qui était molière ?","molière était un auteur de théâtre et comédien français du dix-septième siècle."),
("qui était shakespeare ?","william shakespeare était un dramaturge et poète anglais."),
("qui était léonard de vinci ?","léonard de vinci était un peintre, inventeur et savant italien de la renaissance."),
("qui était picasso ?","pablo picasso était un peintre espagnol, l'un des créateurs du cubisme."),
("où se trouve la joconde ?","la joconde se trouve au musée du louvre, à paris."),
("qui a dit je pense donc je suis ?","rené descartes."),
("qui était socrate ?","socrate était un philosophe grec de l'antiquité."),
("qui était platon ?","platon était un philosophe grec, élève de socrate."),
("qui était aristote ?","aristote était un philosophe grec, élève de platon."),
("qu'est-ce que la philosophie ?","la philosophie cherche à comprendre le monde, la connaissance et la façon de bien vivre."),
]: q(a,b)

# --- France
for a,b in [
("quel est l'hymne national français ?","l'hymne national français est la marseillaise."),
("quelle est la devise de la france ?","liberté, égalité, fraternité."),
("quelle est la fête nationale française ?","la fête nationale française est le 14 juillet."),
("quelles sont les couleurs du drapeau français ?","bleu, blanc, rouge."),
("quel est le symbole de la république française ?","marianne est le symbole de la république française."),
("quel animal symbolise la france ?","le coq symbolise la france."),
("quelle est la hauteur de la tour eiffel ?","la tour eiffel mesure environ 330 mètres."),
("quel est le plus grand musée de paris ?","le plus grand musée de paris est le louvre."),
("quel plat est typique de l'alsace ?","la choucroute est typique de l'alsace."),
("quel plat est typique de la bretagne ?","les crêpes et les galettes sont typiques de la bretagne."),
("quel plat est typique de marseille ?","la bouillabaisse est typique de marseille."),
("de quelle région vient le camembert ?","le camembert vient de normandie."),
("de quoi est fait le pain ?","le pain est fait de farine, d'eau, de sel et de levure."),
("quel est le plus grand port de france ?","marseille est le plus grand port de france."),
]: q(a,b)

# --- Animaux
for a, p_ in [("du chat","le chaton"),("du chien","le chiot"),("du cheval","le poulain"),("de la vache","le veau"),("du mouton","l'agneau"),("du lapin","le lapereau"),("de la poule","le poussin"),("du canard","le caneton"),("du lion","le lionceau"),("de l'ours","l'ourson"),("du cochon","le porcelet"),("de la chèvre","le chevreau"),("du loup","le louveteau"),("de l'éléphant","l'éléphanteau")]:
    q(f"comment s'appelle le petit {a} ?", f"le petit {a} s'appelle {p_}.")
for a, c in [("le lion","rugit"),("le chien","aboie"),("le chat","miaule"),("la vache","meugle"),("le cheval","hennit"),("le loup","hurle"),("le mouton","bêle"),("le cochon","grogne"),("le serpent","siffle"),("la grenouille","coasse"),("l'oiseau","chante"),("le coq","chante cocorico")]:
    q(f"quel est le cri de {a} ?", f"{a} {c}.")
for a,b in [
("quel est le plus grand animal ?","le plus grand animal est la baleine bleue."),
("quel est l'animal terrestre le plus rapide ?","le guépard est l'animal terrestre le plus rapide."),
("quel est le plus grand animal terrestre ?","l'éléphant d'afrique est le plus grand animal terrestre."),
("quel est le plus grand oiseau ?","l'autruche est le plus grand oiseau."),
("combien de pattes a une araignée ?","une araignée a huit pattes."),
("combien de pattes a un insecte ?","un insecte a six pattes."),
("quel mammifère peut voler ?","la chauve-souris est un mammifère qui vole."),
("la baleine est-elle un poisson ?","non, la baleine est un mammifère."),
("que mange un panda ?","le panda mange surtout du bambou."),
("où vit le manchot empereur ?","le manchot empereur vit en antarctique."),
("combien de cœurs a une pieuvre ?","une pieuvre a trois cœurs."),
("qu'est-ce qu'un mammifère ?","un mammifère est un animal dont les petits boivent le lait de leur mère."),
("qu'est-ce qu'un reptile ?","un reptile est un animal à écailles, comme le serpent ou le lézard."),
("qu'est-ce qu'un insecte ?","un insecte est un petit animal à six pattes, comme la fourmi."),
("qu'est-ce qu'un herbivore ?","un herbivore est un animal qui mange des plantes."),
("qu'est-ce qu'un carnivore ?","un carnivore est un animal qui mange de la viande."),
("que fabriquent les abeilles ?","les abeilles fabriquent du miel."),
("que devient une chenille ?","une chenille devient un papillon."),
("que devient un têtard ?","un têtard devient une grenouille."),
("quel animal a une trompe ?","l'éléphant a une trompe."),
("quel animal a le plus long cou ?","la girafe a le plus long cou."),
]: q(a,b)

# --- Langue et temps
jours = ["lundi","mardi","mercredi","jeudi","vendredi","samedi","dimanche"]
for i, j in enumerate(jours):
    q(f"quel jour vient après {j} ?", f"après {j} vient {jours[(i+1)%7]}.")
mois = ["janvier","février","mars","avril","mai","juin","juillet","août","septembre","octobre","novembre","décembre"]
for i, m in enumerate(mois):
    q(f"quel mois vient après {m} ?", f"après {m} vient {mois[(i+1)%12]}.")
for a,b in [
("quels sont les jours de la semaine ?",", ".join(jours[:-1]) + " et dimanche."),
("quels sont les mois de l'année ?",", ".join(mois[:-1]) + " et décembre."),
("quelles sont les quatre saisons ?","le printemps, l'été, l'automne et l'hiver."),
("quand commence le printemps ?","le printemps commence vers le 20 mars."),
("quand commence l'été ?","l'été commence vers le 21 juin."),
("quand commence l'automne ?","l'automne commence vers le 22 septembre."),
("quand commence l'hiver ?","l'hiver commence vers le 21 décembre."),
("quel est le premier mois de l'année ?","le premier mois de l'année est janvier."),
("quel est le dernier mois de l'année ?","le dernier mois de l'année est décembre."),
("quelles sont les couleurs de l'arc-en-ciel ?","rouge, orange, jaune, vert, bleu, indigo et violet."),
("que donne le bleu mélangé au jaune ?","le bleu et le jaune donnent du vert."),
("que donne le rouge mélangé au jaune ?","le rouge et le jaune donnent de l'orange."),
("que donne le bleu mélangé au rouge ?","le bleu et le rouge donnent du violet."),
("que donne le noir mélangé au blanc ?","le noir et le blanc donnent du gris."),
("combien de lettres dans l'alphabet ?","l'alphabet français compte 26 lettres."),
("quelles sont les voyelles ?","a, e, i, o, u et y."),
("qu'est-ce qu'un verbe ?","un verbe est un mot qui exprime une action ou un état."),
("qu'est-ce qu'un nom ?","un nom désigne une personne, un animal, une chose ou une idée."),
("qu'est-ce qu'un adjectif ?","un adjectif décrit une qualité d'un nom."),
("qu'est-ce qu'un synonyme ?","un synonyme est un mot de sens proche, comme content et heureux."),
("qu'est-ce qu'un dictionnaire ?","un dictionnaire est un livre qui explique le sens des mots."),
]: q(a,b)
for a, b in [("grand","petit"),("chaud","froid"),("jour","nuit"),("haut","bas"),("rapide","lent"),("fort","faible"),("jeune","vieux"),("riche","pauvre"),("gentil","méchant"),("ouvert","fermé"),("plein","vide"),("lourd","léger"),("facile","difficile"),("début","fin"),("avant","après"),("dedans","dehors"),("gauche","droite"),("noir","blanc"),("vrai","faux"),("heureux","triste"),("propre","sale"),("long","court"),("sec","mouillé"),("clair","sombre"),("monter","descendre"),("entrer","sortir"),("aimer","détester"),("gagner","perdre"),("acheter","vendre"),("toujours","jamais")]:
    q(f"quel est le contraire de {a} ?", f"le contraire de {a} est {b}.")

# --- Informatique et IA
for a,b in [
("qu'est-ce qu'un ordinateur ?","un ordinateur est une machine qui traite des informations en suivant des programmes."),
("qu'est-ce qu'internet ?","internet est un immense réseau qui relie les ordinateurs du monde entier."),
("qu'est-ce qu'un algorithme ?","un algorithme est une suite d'étapes pour résoudre un problème."),
("qu'est-ce qu'un programme ?","un programme est une suite d'instructions exécutées par un ordinateur."),
("qu'est-ce qu'un processeur ?","le processeur est la puce qui effectue les calculs de l'ordinateur."),
("qu'est-ce que la mémoire vive ?","la mémoire vive stocke temporairement les données utilisées par l'ordinateur."),
("qu'est-ce que l'intelligence artificielle ?","l'intelligence artificielle permet aux machines d'accomplir des tâches qui demandent de l'intelligence."),
("qu'est-ce qu'un réseau de neurones ?","un réseau de neurones est un modèle de calcul inspiré du cerveau."),
("qu'est-ce qu'un réseau de neurones à impulsions ?","c'est un réseau où les neurones communiquent par des impulsions brèves, comme dans le cerveau."),
("qu'est-ce qu'un transformeur ?","le transformeur est l'architecture de réseau de neurones utilisée par la plupart des grands modèles de langage."),
("qui a inventé le web ?","tim berners-lee a inventé le web en 1989."),
("qui est considéré comme le père de l'informatique ?","alan turing est souvent considéré comme le père de l'informatique."),
("qu'est-ce que le binaire ?","le binaire est un système qui n'utilise que deux chiffres, 0 et 1."),
("qu'est-ce qu'un octet ?","un octet est un groupe de huit bits."),
]: q(a,b)

# Variantes « c'est quoi » pour les définitions (robustesse)
extra = []
for l in L:
    qq, rr = l.split(" = ", 1)
    for pre in ("qu'est-ce qu'un ", "qu'est-ce qu'une ", "qu'est-ce que la ", "qu'est-ce que le ", "qu'est-ce que l'"):
        if qq.startswith(pre):
            reste = qq[len("qu'est-ce que "):] if qq.startswith("qu'est-ce que ") else qq[len("qu'est-ce qu'"):]
            extra.append(f"c'est quoi {reste} = {rr}")
            break
L.extend(extra)

vus = set(); sortie = []
for l in L:
    k = l.split(" = ")[0]
    if k not in vus:
        vus.add(k); sortie.append(l)
import re
def contracter(t):
    t = re.sub(r"\bde le ", "du ", t)
    t = re.sub(r"\bde les ", "des ", t)
    t = re.sub(r"\bà le ", "au ", t)
    t = re.sub(r"\bà les ", "aux ", t)
    return t
sortie = [contracter(l) for l in sortie]
open(sys.argv[1], "w").write("# Culture générale (générée par outils/culture.py)\n" + "\n".join(sortie) + "\n")
print(len(sortie), "paires")
