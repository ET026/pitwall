## Issue

<!-- Use "Part of #12" if the ticket is not finished after this. -->

Closes #

## Why

<!-- The problem, in one or two sentences. -->

## What

<!-- What changes, and any choice a reviewer would not expect. -->

## Database changes

<!--
No new or changed migration? Write "None".

Otherwise, draw the tables that change and the tables they point to. Mark each column that
is new, changed or removed, and say what happens to rows that already exist. For example:

```mermaid
erDiagram
    users ||--o{ predictions : makes
    race_weekends ||--o{ predictions : "is for"
    predictions {
        bigint id PK
        bigint user_id FK "unique with race_weekend_id"
        bigint race_weekend_id FK
        timestamp submitted_at "new"
        string note "removed"
    }
```
-->

## Upgrade notes

<!--
What does someone who runs their own Pitwall need to know or do? Think of a new setting in
.env, a manual step, or points from past races that change. Nothing? Write "None".
-->

## Testing

<!-- What you ran or looked at, and what you did not. Add a screenshot if the page looks different. -->
