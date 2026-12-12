---
name: pr
description: Push de huidige Pitwall-branch en open een pull request naar master die het ticket sluit, en volg daarna de CI. Gebruik dit als de gebruiker daar zelf om vraagt, met "/pr", "maak een PR", "open een pull request", "zet dit online voor review" of "push dit". Niet uit jezelf starten. De PR wordt nooit door Claude gemerged.
---

# Pull request

`master` is beschermd: alles gaat via een PR met groene CI ("Rust" en "Frontend") en een goedkeuring. Dat de gebruiker om deze skill vraagt, is toestemming om te pushen en de PR te openen. Het is geen toestemming om te mergen.

## 1. Controleer of het kan

```bash
git branch --show-current
git status --short
git fetch -q origin && git log --oneline origin/master..HEAD
cat "$(git rev-parse --absolute-git-dir)/pitwall-gevalideerd"; git rev-parse HEAD
```

- Je staat op een eigen branch, niet op `master`.
- Alles is gecommit. Zo niet, gebruik dan eerst `klaar`.
- De twee hashes zijn gelijk. Zo niet, dan is deze commit niet gevalideerd: gebruik eerst `valideren`. Slaagt die niet, open dan geen PR, tenzij de gebruiker een concept-PR wil (`--draft`).
- Kijk in elke commit (`git log -p origin/master..HEAD`) of er geen wachtwoorden, sleutels, `.env` of echte racedata in zitten. De einddiff is niet genoeg: wat een latere commit weghaalt, staat nog in de geschiedenis. De repo is openbaar, en wat gepusht is, krijg je niet meer echt weg.

Is `origin/master` intussen veranderd en geeft dat conflicten, los die dan eerst op met `git merge origin/master` en valideer opnieuw.

## 2. Push en open

```bash
git push -u origin HEAD
gh pr create --base master --title "<titel>" --body-file <bestand>
```

Bestaat er al een open PR voor deze branch, dan is pushen genoeg. Werk de beschrijving bij als die niet meer klopt.

De titel en beschrijving zijn in het Engels. De titel zegt wat er verandert, zonder voorvoegsel. Staat er een `.github/pull_request_template.md`, gebruik dan die. Anders:

```markdown
Closes #<nummer>

## Why
<het probleem, in een of twee zinnen>

## What
<de wijzigingen die een reviewer moet kennen, en keuzes die niet vanzelf spreken>

## Testing
<wat je echt hebt gedraaid of bekeken, en wat niet>
```

Gebruik `Closes` alleen als alles onder "Done when" af is. Anders sluit GitHub het ticket te vroeg. Schrijf dan `Part of #<nummer>` en noem wat er nog ontbreekt.

## 3. Volg de CI

```bash
gh pr checks --watch --interval 15
```

Faalt er iets, lees dan `gh run view <id> --log-failed`, los het op, valideer en push opnieuw. Slaagt het lokaal maar niet op GitHub, zoek dan naar het verschil, zoals de versie van Postgres of een bestand dat niet gecommit is.

## 4. Rond af

Geef de link, de stand van de CI en wat de reviewer moet weten. Mergen doet de gebruiker. GitHub laat niemand de eigen PR goedkeuren, dus voor een eigen PR gebruikt de beheerder de bypass-optie op de PR-pagina.

Zeg dat `/klaar` na de merge de worktree opruimt.
