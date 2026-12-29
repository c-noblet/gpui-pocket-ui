## Les schémas

La photosynthèse, en organigramme :

```mermaid
flowchart TD
  A[Lumière] --> B{Chlorophylle ?}
  B -->|oui| C[Glucose]
  B -->|non| D[Rien]
  subgraph Chloroplaste
    C --> E((O₂))
  end
```

Une séquence :

```mermaid
sequenceDiagram
  participant C as Client
  participant S as Serveur
  C->>S: Demande de la leçon
  S-->>C: Réponse
  Note over C,S: Une fois par jour
  loop Révision
    C->>S: Question
  end
```

Un schéma large défile de côté :

```mermaid
gantt
  title Révisions
  dateFormat YYYY-MM-DD
  section Maths
  Algèbre :a1, 2027-01-01, 10d
  Géométrie :after a1, 7d
```

```mermaid
classDiagram
  Animal <|-- Canard
  Animal : +int age
  Canard : +nager()
```

```mermaid
stateDiagram-v2
  [*] --> Repos
  Repos --> Marche : pousser
  Marche --> Repos
  Marche --> [*]
```

```mermaid
erDiagram
  CLIENT ||--o{ COMMANDE : passe
  COMMANDE ||--|{ LIGNE : contient
```

```mermaid
pie title Atmosphère
  "Azote" : 78
  "Oxygène" : 21
  "Autres" : 1
```

Huit parts :

```mermaid
pie title Une journée
  "Sommeil" : 8
  "Cours" : 6
  "Devoirs" : 3
  "Repas" : 2
  "Sport" : 2
  "Trajets" : 1
  "Lecture" : 1
  "Autres" : 1
```

```mermaid
timeline
  title Histoire
  1789 : Révolution
  1815 : Waterloo
  1914 : Guerre
```

```mermaid
quadrantChart
  x-axis Facile --> Difficile
  y-axis Rare --> Fréquent
  Chat: [0.3, 0.6]
  Chien: [0.7, 0.8]
```

```mermaid
journey
  title Ma journée
  section Matin
    Réveil: 3: Moi
    Cours: 5: Moi, Prof
```

```mermaid
gitGraph
  commit
  branch essai
  commit
  checkout main
  merge essai
```

Les autres sortes restent du code :

```mermaid
mindmap
  root((Cellule))
    Noyau
```
