---
name: valideren
description: Controleer of het werk in de huidige Pitwall-worktree echt goed is, met dezelfde controles als de CI (fmt, clippy, tests, types, lint, build) en een blik op de kwaliteit van de tests. Gebruik dit bij "/valideren", "werkt alles", "draai de tests", "check alles", "is dit goed genoeg", en altijd vóór een PR.
---

# Valideren

## 1. Draai de controles

```bash
"$(git rev-parse --show-toplevel)/.claude/skills/valideren/scripts/valideer.sh"
```

Geef het tot 10 minuten de tijd. De eerste keer in een nieuwe worktree compileert het veel, daarna gaat het snel. Alle stappen draaien, ook als er een faalt, zodat je alle problemen in één keer ziet.

Slaagt alles en is al het werk gecommit, dan markeert het script deze commit als gevalideerd. De skill `pr` controleert die markering. Een nieuwe commit heeft dus een nieuwe validatie nodig.

## 2. Als er iets faalt

Zoek de oorzaak en los die op als hij bij dit ticket hoort. Maak een controle niet groen door een test te verwijderen, een assertie af te zwakken of een waarschuwing uit te zetten: dan zegt groen niets meer. Denk je dat de test zelf fout is, leg dan uit waarom en vraag het.

Faalt er iets dat al op `origin/master` fout ging, meld dat dan apart.

**Postgres is niet bereikbaar:** de webtests zijn dan niet gedraaid, en dat is geen geslaagde validatie. Vertel hoe Postgres gestart kan worden, en laat de gebruiker dat doen.

## 3. Kijk of de tests iets bewijzen

Groene controles zeggen alleen iets over wat getest wordt. Kijk naar de diff tegen `origin/master`:

- Is er voor elk punt onder "Done when" een test die zou falen als het gedrag stuk was?
- Zijn de randgevallen uit het ticket getest, en niet alleen het goede geval?
- Is zichtbaar gedrag in `web/` ook echt bekeken in de draaiende app? Die draait op `APP_URL` uit `web/.env`.
- Veranderde een CI-commando in `.github/workflows/ci.yml`? Pas dan ook `valideer.sh` aan.

## 4. Meld het resultaat

Begin met geslaagd of niet geslaagd. Noem daarna wat er faalde, wat je hebt opgelost en wat niet gecontroleerd is. Laat niets weg omdat het klein lijkt.
