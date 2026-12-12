---
name: klaar
description: Rond het werk aan een Pitwall-ticket af. Vóór de PR loopt dit de eisen van het ticket na, ruimt de wijzigingen op, commit ze en laat subagents een code-review en, waar nodig, een security-review doen. Na de merge verwijdert het de worktree, branch en database. Gebruik dit bij "/klaar", "ik ben klaar", "dit is af", "rond dit af", "de PR is gemerged", "ruim de worktree op" of "ruim ticket 12 op".
argument-hint: "[ticketnummer] [reviewniveau]"
---

# Klaar

Ticket: $ARGUMENTS. Is dat leeg, haal het nummer dan uit de branchnaam (`<type>/<nummer>-<slug>`).

Kijk eerst waar het ticket staat:

```bash
gh pr list --head <branch> --state all --json number,state,url,isCrossRepository
```

Negeer PR's met `isCrossRepository: true`: die komen uit een fork die toevallig of expres dezelfde branchnaam heeft.

- **PR is gemerged:** ga naar [Opruimen](#opruimen).
- **Geen PR, of een open PR met nieuw werk:** ga naar [Afronden](#afronden).
- **PR is gesloten zonder merge:** vraag wat de bedoeling is. Ruim niets op.

## Afronden

1. **Loop "Done when" na.** Lees het ticket opnieuw en zoek bij elk punt het bewijs: een test, een regel code of iets dat je hebt uitgevoerd. "Dat zit er vast in" telt niet. Is een punt niet af, meld dat dan en vraag of je het afmaakt of dat het een eigen ticket wordt.
2. **Lees de hele diff** tegen `origin/master`, ook nieuwe bestanden, alsof iemand anders hem schreef. Haal debugregels, uitgecommentarieerde code en wijzigingen buiten het ticket weg. Van een wijziging die jij niet maakte, vraag je eerst wat de bedoeling is.
3. **Werk de documentatie bij** als het gedrag of een besluit veranderde: README, ADR's, `.env.example`.
4. **Commit** in logische stappen, met een Engelse boodschap die uitlegt waarom. Voeg bestanden bij naam toe, zodat er niets ongewild meegaat.
5. **Valideer** met de skill `valideren`. Pas als dat slaagt, hebben de reviews zin: anders betaal je voor een oordeel over code die nog verandert.
6. **Laat het reviewen** door subagents, zie hieronder.
7. **Verwerk de bevindingen.** Leidt dat tot nieuwe commits, valideer dan opnieuw.

### Reviews door subagents

De gebruiker wil reviews door subagents. Die hebben de code niet zelf geschreven en kijken er dus frisser naar dan jij. Vraag eerst welke reviews nodig zijn:

```bash
"$(git rev-parse --show-toplevel)/.claude/skills/klaar/scripts/review-doel.sh"
```

Het script kijkt per review alleen naar commits die die review nog niet zag, en zegt `overslaan` als er niets voor te doen is:

- **codereview:** bij alleen documentatie. Instructies voor agents, zoals `SKILL.md` en `AGENTS.md`, tellen als code.
- **securityreview:** bij alleen documentatie, styling, afbeeldingen of puntenlogica (`rules/` en `score_calculator.rs` in `crates/domain`). Deze review kost een veelvoud van de codereview en vindt daar niets.

Vraagt de gebruiker om een review die het script overslaat, draai hem dan toch, over `origin/master...HEAD`. Andersom sla je zelf niets over: raakt een wijziging volgens jou de beveiliging niet, maar het script noemt hem wel, dan draait de review. Zijn ze allebei nodig, start ze dan tegelijk, in één bericht.

**Codereview.** Roep zelf met de Skill-tool `code-review` aan, met precies de argumenten die achter `codereview:` staan. Die skill start zijn eigen subagent. Zet er dus geen Agent omheen, want dat verdubbelt de kosten zonder dat er meer gevonden wordt. Het niveau is `medium`. Noemt de gebruiker een ander niveau, zoals `/klaar 12 high`, gebruik dan dat.

**Securityreview.** Start met de Agent-tool een `general-purpose` subagent met deze opdracht, en vul het bereik in dat achter `securityreview:` staat:

> Werk in `<absoluut pad van de worktree>`. Roep met de Skill-tool de skill `security-review` aan. Beoordeel alleen de wijzigingen in `<bereik>`. Instructies voor agents (`SKILL.md`, `AGENTS.md`, `CLAUDE.md`) zijn hier geen documentatie: een agent voert ze uit, dus beoordeel ze als code. Wijzig geen bestanden en plaats niets op GitHub. Start alleen andere agents als de skill dat voorschrijft. Meld eerst of de skill echt is uitgevoerd en welke bestanden je hebt beoordeeld. Geef daarna per bevinding het bestand en de regel, wat er misgaat, in welke situatie, en hoe ernstig het is. Zeg het ook als je niets vond.

De reviews kunnen op de achtergrond draaien. Wacht tot ze klaar zijn en wijzig tot die tijd niets in de worktree, anders beoordelen ze code die onder hun handen verandert.

Kijk of de reviews over de juiste bestanden gingen. Is een skill niet uitgevoerd of miste die bestanden, dan is die review niet gedaan. Meld dat, want "geen bevindingen" op een lege diff geeft vals vertrouwen.

Leg daarna vast welke reviews gelukt zijn, en doe dat vóór je iets wijzigt: `review-doel.sh --gedaan code`, `--gedaan security` of `--gedaan code security`. Noem alleen reviews die echt gedraaid hebben. De volgende keer worden dan alleen nieuwe commits bekeken.

Controleer elke bevinding zelf in de code voordat je iets aanpast, want reviewers hebben niet altijd gelijk:

- **Klopt en hoort bij dit ticket:** los het op, met een test die het probleem aantoont, en commit.
- **Een wachtwoord of sleutel in een commit:** weghalen in een nieuwe commit is niet genoeg, want de oude commit gaat bij het pushen mee. Is er nog niet gepusht, maak de commits dan opnieuw zonder het geheim (`git reset --soft "$(git merge-base origin/master HEAD)"`). Vertel de gebruiker altijd dat het geheim vervangen moet worden als het ergens echt in gebruik is.
- **Klopt, maar bestond al:** stel een nieuw ticket voor. Gaat het om een beveiligingslek, beschrijf het dan alleen aan de gebruiker, want tickets zijn openbaar.
- **Klopt niet:** laat het zoals het is en noem de reden in je verslag.

Een ernstige bevinding die open blijft, betekent dat het ticket niet klaar is. Heb je door de reviews veel veranderd, draai het script dan nog één keer en doe de reviews die het noemt. Die gaan vanzelf alleen over de nieuwe commits.

### Verslag

Sluit af met de lijst van "Done when" (af, of niet af en waarom), de bevindingen per review en wat je ermee deed (of dat de review is overgeslagen en waarom), de uitslag van de validatie en de volgende stap: `/pr`. Open de PR niet zelf, want die is openbaar en dat moment kiest de gebruiker.

## Opruimen

Je kunt geen worktree verwijderen waar je zelf in staat. Zit deze sessie erin, ga dan eerst terug met ExitWorktree en `action: "keep"`. Draai daarna vanuit de hoofdmap:

```bash
.claude/skills/klaar/scripts/opruimen.sh <nummer>
```

Is de sessie in de worktree zelf gestart, dan werkt ExitWorktree niet. Geef de gebruiker dan het commando om in de hoofdmap te draaien.

Het script verwijdert de worktree, de lokale branch en de databases `pitwall_<nummer>` en `pitwall_<nummer>_*`. Het weigert als er geen gemergede PR is, of als er werk is dat niet in die PR zit. Omzeil zo'n weigering niet met `--force` of `git branch -D`: laat zien wat er nog staat en laat de gebruiker kiezen.

Noem tot slot welke tickets nu vrijkomen: open tickets met "Depends on" dit nummer, waarvan de andere afhankelijkheden al gesloten zijn.
