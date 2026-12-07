/* Mutual — interactive pool dashboard + claim flow with voting.
   Everything here runs client-side. Nothing is sent anywhere:
   no wallet is connected, no contract is deployed, no funds move.
   The pool, members, claims and votes are an illustrative example
   used to show how a real Mutual pool works. */
(function () {
  "use strict";

  /* ---------- illustrative example data ---------- */
  var MONTHLY_CONTRIBUTION = 50; // USDC per member
  var POOL_BALANCE = 4860;       // USDC, illustrative
  var PAID_THIS_MONTH = 16;      // members who have paid this month

  var members = [
    { name: "Rosa",     joined: "Mar 2026", contribution: 50 },
    { name: "Dev",      joined: "Mar 2026", contribution: 50 },
    { name: "Amara",    joined: "Apr 2026", contribution: 50 },
    { name: "Jonas",    joined: "Apr 2026", contribution: 50 },
    { name: "Priya",    joined: "May 2026", contribution: 50 },
    { name: "Marcus",   joined: "May 2026", contribution: 50 },
    { name: "Lena",     joined: "Jun 2026", contribution: 50 },
    { name: "Tomás",    joined: "Jun 2026", contribution: 50 },
    { name: "Aisha",    joined: "Jul 2026", contribution: 50 },
    { name: "Ben",      joined: "Jul 2026", contribution: 50 },
    { name: "Mei",      joined: "Aug 2026", contribution: 50 },
    { name: "Carlos",   joined: "Aug 2026", contribution: 50 },
    { name: "Nadia",    joined: "Sep 2026", contribution: 50 },
    { name: "Owen",     joined: "Sep 2026", contribution: 50 },
    { name: "Fatima",   joined: "Oct 2026", contribution: 50 },
    { name: "Sam",      joined: "Oct 2026", contribution: 50 },
    { name: "Grace",    joined: "Nov 2026", contribution: 50 },
    { name: "Eli",      joined: "Nov 2026", contribution: 50 }
  ];

  var claims = [
    {
      id: 1,
      name: "Rosa",
      amount: 620,
      reason: "Emergency care",
      note: "Broke my wrist cycling to work. The emergency visit, X-rays and cast came to $620 after insurance. I can cover the follow-up visits myself — I just need help with this bill.",
      filed: "Dec 2, 2026",
      votesFor: 7,
      votesAgainst: 1
    },
    {
      id: 2,
      name: "Dev",
      amount: 340,
      reason: "Prescription medicine",
      note: "My asthma inhaler prescription jumped in price this year and my plan only covers part of it. $340 covers a three-month supply while I sort out a cheaper option with my doctor.",
      filed: "Dec 4, 2026",
      votesFor: 4,
      votesAgainst: 0
    },
    {
      id: 3,
      name: "Amara",
      amount: 1150,
      reason: "Surgery or procedure",
      note: "I need a knee arthroscopy after a fall on the stairs. The hospital bill is $1,150 after insurance. I have the surgery date booked and the bill attached — thank you for considering it.",
      filed: "Dec 5, 2026",
      votesFor: 9,
      votesAgainst: 2
    }
  ];

  var nextClaimId = 4;
  var votedClaims = {}; // claim id -> "approve" | "decline" (one vote per claim, this visit)

  function majority() {
    return Math.floor(members.length / 2) + 1;
  }

  function isApproved(claim) {
    return claim.votesFor >= majority();
  }

  /* ---------- helpers ---------- */
  function $(id) { return document.getElementById(id); }

  function fmtUsd(n) {
    return "$" + n.toLocaleString("en-US", { maximumFractionDigits: 2 });
  }

  function fmtUsdc(n) {
    return n.toLocaleString("en-US", { maximumFractionDigits: 2 }) + " USDC";
  }

  function esc(text) {
    return String(text)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  /* ---------- dashboard stats ---------- */
  function renderStats() {
    var openCount = claims.filter(function (c) { return !isApproved(c); }).length;
    var monthlyTotal = members.reduce(function (sum, m) { return sum + m.contribution; }, 0);
    var fundedPct = Math.round((PAID_THIS_MONTH / members.length) * 100);

    $("statMembers").textContent = members.length;
    $("statContribution").textContent = fmtUsd(MONTHLY_CONTRIBUTION);
    $("statBalance").textContent = fmtUsdc(POOL_BALANCE);
    $("statBalanceSub").textContent = "available to pay claims · " + fmtUsdc(monthlyTotal) + " comes in each month";
    $("statClaims").textContent = openCount;
    $("statClaimsSub").textContent = "awaiting a vote";
    $("majorityNote").textContent = majority() + " yes votes out of " + members.length + " members";

    $("heroBalance").textContent = fmtUsdc(POOL_BALANCE);
    $("heroMembers").textContent = members.length;
    $("heroClaims").textContent = openCount;
    $("heroFundedPct").textContent = fundedPct + "%";
    $("heroFundedBar").style.width = fundedPct + "%";
    $("heroFundedNote").textContent = PAID_THIS_MONTH + " of " + members.length + " members have paid this month · " +
      fmtUsdc(PAID_THIS_MONTH * MONTHLY_CONTRIBUTION) + " in so far.";

    $("claimPoolBalance").textContent = fmtUsdc(POOL_BALANCE);
    $("membersFoot").textContent = members.length + " members · " + fmtUsdc(monthlyTotal) +
      " contributed every month · all figures in this pool are illustrative.";
  }

  /* ---------- members list ---------- */
  function renderMembers() {
    var rows = members.map(function (m) {
      return "<tr><td>" + esc(m.name) + "</td><td>" + esc(m.joined) + "</td><td>" +
        fmtUsd(m.contribution) + "</td></tr>";
    }).join("");
    $("membersRows").innerHTML = rows;
  }

  /* ---------- claims list ---------- */
  function renderClaims() {
    var list = $("claimsList");

    var html = "";
    claims.forEach(function (claim) {
      var approved = isApproved(claim);
      var voted = votedClaims[claim.id];
      var pct = Math.min(100, Math.round((claim.votesFor / majority()) * 100));
      var statusBadge = approved
        ? '<span class="badge badge-approved">Approved — ready to pay</span>'
        : '<span class="badge badge-open">Open — voting</span>';
      var statusLine = approved
        ? '<span class="vote-status approved">Approved — ready to pay. The pool contract would now release ' + fmtUsdc(claim.amount) + ' to ' + esc(claim.name) + '.</span>'
        : '<span class="vote-status">' + claim.votesFor + ' of ' + majority() + ' yes votes needed to approve.</span>';

      html += '<article class="claim-card' + (approved ? ' is-approved' : '') + '">' +
        '<div class="claim-head"><div><span class="claim-title">' + esc(claim.name) + '</span> ' +
        statusBadge + '</div><span class="claim-amount">' + fmtUsdc(claim.amount) + '</span></div>' +
        '<span class="claim-reason">' + esc(claim.reason) + '</span>' +
        '<p class="claim-note">' + esc(claim.note) + '</p>' +
        '<p class="claim-meta">Filed ' + esc(claim.filed) + ' · ' + claim.votesFor + ' approve · ' +
        claim.votesAgainst + ' decline</p>' +
        '<div class="vote-row">' +
        '<button type="button" class="vote-btn vote-approve" data-claim="' + claim.id + '" data-vote="approve"' +
        (voted || approved ? ' disabled' : '') + '>Approve</button>' +
        '<button type="button" class="vote-btn vote-decline" data-claim="' + claim.id + '" data-vote="decline"' +
        (voted || approved ? ' disabled' : '') + '>Decline</button>' +
        '<span class="vote-counts"><span class="yes">' + claim.votesFor + ' yes</span> · ' +
        '<span class="no">' + claim.votesAgainst + ' no</span></span>' +
        (voted ? '<span class="vote-status">You voted ' + (voted === "approve" ? "yes" : "no") + ' — thanks.</span>' : '') +
        '</div>' +
        '<div class="vote-progress" aria-hidden="true"><span style="width:' + pct + '%"></span></div>' +
        '<p class="claim-meta" style="margin:10px 0 0">' + statusLine + '</p>' +
        '</article>';
    });

    list.innerHTML = html;
    $("claimsEmpty").hidden = claims.length > 0;
  }

  function vote(claimId, choice) {
    var claim = null;
    claims.forEach(function (c) { if (c.id === claimId) claim = c; });
    if (!claim || votedClaims[claimId] || isApproved(claim)) return;

    votedClaims[claimId] = choice;
    if (choice === "approve") { claim.votesFor += 1; }
    else { claim.votesAgainst += 1; }

    renderClaims();
    renderStats();
  }

  /* ---------- claim form ---------- */
  function showErr(msg) {
    var box = $("claimErr");
    box.textContent = msg;
    box.hidden = false;
    $("claimOk").hidden = true;
  }

  function showOk(msg) {
    var box = $("claimOk");
    box.textContent = msg;
    box.hidden = false;
    $("claimErr").hidden = true;
  }

  function submitClaim(event) {
    event.preventDefault();

    var nameEl = $("claimName");
    var amountEl = $("claimAmount");
    var reasonEl = $("claimReason");
    var noteEl = $("claimNote");
    var fields = [nameEl, amountEl, reasonEl, noteEl];
    fields.forEach(function (f) { f.classList.remove("input-err"); });

    var name = nameEl.value.trim();
    var amount = parseFloat(amountEl.value);
    var reason = reasonEl.value;
    var note = noteEl.value.trim();

    if (!name) {
      nameEl.classList.add("input-err");
      showErr("Please add your first name so the group knows who is asking.");
      nameEl.focus();
      return;
    }
    if (isNaN(amount) || amount <= 0) {
      amountEl.classList.add("input-err");
      showErr("Please enter an amount in USDC greater than zero.");
      amountEl.focus();
      return;
    }
    if (!reason) {
      reasonEl.classList.add("input-err");
      showErr("Please choose what the claim is for.");
      reasonEl.focus();
      return;
    }
    if (!note) {
      noteEl.classList.add("input-err");
      showErr("Please add a few sentences about what happened, so members can vote fairly.");
      noteEl.focus();
      return;
    }

    var today = new Date().toLocaleDateString("en-US", { month: "short", day: "numeric", year: "numeric" });
    claims.unshift({
      id: nextClaimId++,
      name: name,
      amount: Math.round(amount * 100) / 100,
      reason: reason,
      note: note,
      filed: today,
      votesFor: 0,
      votesAgainst: 0
    });

    renderClaims();
    renderStats();

    var overBalance = amount > POOL_BALANCE;
    showOk("Your claim for " + fmtUsdc(amount) + " is now on the dashboard above — the group can vote on it. " +
      (overBalance
        ? "Note: this is more than the pool currently holds (" + fmtUsdc(POOL_BALANCE) + "), so it could only be paid in part until the pool refills."
        : "It needs " + majority() + " yes votes from the " + members.length + " members to be approved.") +
      " This is a demo — no funds move and the claim exists on this page only.");

    $("claimForm").reset();
    document.getElementById("pool").scrollIntoView({ behavior: "smooth" });
  }

  /* ---------- wire up ---------- */
  $("claimsList").addEventListener("click", function (event) {
    var btn = event.target.closest("[data-claim]");
    if (!btn) return;
    vote(parseInt(btn.getAttribute("data-claim"), 10), btn.getAttribute("data-vote"));
  });

  $("claimForm").addEventListener("submit", submitClaim);

  renderStats();
  renderMembers();
  renderClaims();
})();
