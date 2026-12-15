# Queries

**Who can see which information?** Define the reader, scope, returned information and what stays hidden. Explain ordering and how current or consistent the result must be. Keep changes to state in commands.

- [QRY-001 · GetShop](qry-001-getshop.md) - Return published offers, the authenticated basket, its estimate and the same customer’s order history from one snapshot.
- [QRY-002 · ListOffers](qry-002-listoffers.md) - Show merchants all offers, including unpublished entries and previous prices.
- [QRY-003 · ListMyOrders](qry-003-listmyorders.md) - Show the owner’s orders newest first, with current estimates, exact decisions and any confirmed total.
- [QRY-004 · GetProposal](qry-004-getproposal.md) - Return the deadline and resolution for one proposal key to the technical observer.
- [QRY-005 · ListDueProposals](qry-005-listdueproposals.md) - Return at most 64 candidates ordered by deadline and order reference.
- [QRY-006 · ListPreparations](qry-006-listpreparations.md) - Show open work in creation order.
