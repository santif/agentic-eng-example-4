# Queries

**Who can see which information?** Define the reader, scope, returned information and what stays hidden. Explain ordering and how current or consistent the result must be. Keep changes to state in commands.

- [QRY-001 · GetShop](qry-001-getshop.md) - A customer reads the published offers, their own basket with its estimate and their own orders from one consistent snapshot.
- [QRY-002 · ListOffers](qry-002-listoffers.md) - A merchant reads every offer, including unpublished ones, with its version and previous price.
- [QRY-003 · ListMyOrders](qry-003-listmyorders.md) - A customer reads their own orders newest first, with status, estimate, weight proposals and any confirmed total.
- [QRY-004 · GetProposal](qry-004-getproposal.md) - The consent observer reads the deadline and outcome of one opened proposal.
- [QRY-005 · ListDueProposals](qry-005-listdueproposals.md) - The deadline sweep reads up to 64 pending proposals at or beyond their deadline, earliest first.
- [QRY-006 · ListPreparations](qry-006-listpreparations.md) - Pickers see the active queue. Only the assigned picker sees the items and remaining work.
- [QRY-007 · Inspect delivery](qry-007-inspect-delivery.md) - Operators read outstanding publications, overdue decisions and delivery backlog by consumer.
