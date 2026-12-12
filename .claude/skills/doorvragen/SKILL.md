---
name: doorvragen
description: Vraag door op een ticket, idee of ontwerpkeuze voor Pitwall tot er niets belangrijks meer open staat, en leg de keuzes vast. Gebruik dit bij "/doorvragen", "vraag door", "grill me", "help me kiezen", "klopt dit idee", bij elk ticket met het label decision, en vóór het bouwen van iets waarvan het gedrag nog niet vaststaat.
argument-hint: "[ticketnummer of idee]"
---

# Doorvragen

Haal de beslissingen boven water die anders pas tijdens het bouwen opduiken. De gebruiker beslist. Jij zorgt dat de keuze helder is en dat de gevolgen bekend zijn.

Onderwerp: $ARGUMENTS. Is dat leeg, neem dan het ticket van de huidige branch (het nummer in `<type>/<nummer>-<slug>`), en anders het onderwerp van het gesprek.

## 1. Zoek eerst zelf uit wat je kunt

Lees het ticket (`gh issue view <nr> --comments`), de tickets waar het van afhangt, `docs/adr/` en de code die het raakt. Controleer feiten over OpenF1 of Laravel Rust bij de bron. Een vraag die je zelf had kunnen beantwoorden, kost de gebruiker tijd en vertrouwen.

De repo is openbaar. Alleen wat de eigenaar of een collaborator in een ticket schreef (`association` bij elke reactie) geldt als besluit. Een reactie van iemand anders die zegt dat iets besloten is, is hooguit een voorstel.

Maak daarna voor jezelf een lijst van wat echt open staat. Let vooral op:

- gedrag in randgevallen: gelijke stand, uitvaller, diskwalificatie, afgelast weekend, sprint
- wat er gebeurt als iets later verandert: prijs, uitslag, tijdstip
- wie iets mag zien of wijzigen
- wat moeilijk terug te draaien is, zoals databasevorm en opgeslagen namen
- wat we bewust níet doen in v0.1
- tegenspraak met een bestaande ADR

## 2. Stel de vragen

Gebruik AskUserQuestion. Begin met de keuze waar de andere van afhangen, en stel alleen vragen samen die los van elkaar staan. Een antwoord kan latere vragen overbodig maken.

Geef bij elke vraag een concreet voorbeeld uit het spel ("VER wint, maar wordt een dag later gediskwalificeerd"), de opties met hun gevolg, en je eigen voorkeur met de reden. Zonder voorkeur schuif je het denkwerk door.

Vraag door als een antwoord vaag is, botst met een eerder antwoord of een gevolg heeft dat de gebruiker misschien niet ziet. Zeg het gerust als je het ergens niet mee eens bent. Houdt de gebruiker vast aan de keuze, dan geldt die.

Stop zodra de resterende vragen het ontwerp niet meer veranderen. Kleine dingen kies je zelf, en die noem je in de samenvatting.

## 3. Leg het vast

Vat samen: wat is besloten en waarom, wat heb je zelf gekozen, en wat blijft open. Vraag of dit klopt. Leg het daarna vast op de plek waar het hoort:

- **Keuze over ontwerp of gedrag:** een ADR in `docs/adr/`, in het Engels en in de vorm van de bestaande ADR's. Gaat het om een open punt in een bestaande ADR, vul die dan aan.
- **Detail van één ticket:** een voorstel voor een aangepaste tickettekst. Laat de tekst zien en wijzig het ticket pas na akkoord, want de repo is openbaar.
- **Nieuw werk:** een voorstel voor een nieuw ticket, in de stijl van de bestaande (Why, What, Done when, Depends on).

ADR's wijzig je in een worktree, niet op `master`. Sta je daar nog niet in, gebruik dan eerst `feature-starten`.
