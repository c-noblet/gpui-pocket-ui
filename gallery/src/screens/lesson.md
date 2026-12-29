# La photosynthèse

La **photosynthèse** permet aux plantes de fabriquer leur nourriture à partir de la
*lumière*. Elle a lieu dans les **chloroplastes**, qui contiennent la `chlorophylle`.
Pour aller plus loin, lis [la fiche de Wikipédia](https://fr.wikipedia.org/wiki/Photosynth%C3%A8se).

## Les deux étapes

1. La **phase claire**, qui a besoin de lumière :
   - l'eau est coupée en deux ;
   - de l'oxygène est rejeté ;
   - de l'énergie est mise en réserve :
     - sous forme d'ATP ;
     - sous forme de NADPH.
2. Le **cycle de Calvin**, qui peut continuer un moment sans lumière : le CO₂ de l'air
   devient un sucre.

> Sans photosynthèse, l'atmosphère ne contiendrait presque pas d'oxygène.
> C'est ~~un détail~~ une condition de la vie animale.

### L'équation, en code

```python
def photosynthese(co2: int, eau: int) -> tuple[str, int]:
    """6 CO2 + 6 H2O -> C6H12O6 + 6 O2"""
    molecules = min(co2, eau) // 6
    return ("C6H12O6" * molecules, 6 * molecules)
```

### Comparer avec la respiration

| Processus | Lieu | Consomme | Rejette | Énergie | Quand |
|---|---|---|---|---|---|
| Photosynthèse | chloroplaste | CO₂ et eau | oxygène | stockée | le jour |
| Respiration | mitochondrie | sucre et oxygène | CO₂ et eau | libérée | jour et nuit |

Un mot très long, pour voir : ribulose-1,5-bisphosphatecarboxylaseoxygénaseribulose.

![Schéma d'un chloroplaste](https://example.org/chloroplaste.png)

---

- [x] Relire la leçon
- [ ] Répondre à la question : *pourquoi les feuilles sont-elles vertes ?*
