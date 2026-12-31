---
title: 360° guided tour
last_modified_date: 2026-12-31 17:02:29
---

<h2 align="center"><span style="color:#F87115"><b> 🚧 This post is under construction 🚧</b></span></h2>

# 360° guided tour

{% include family_toc.html %}

## Introduction

Imagine... Imagine you are sitting with a friend, listing the passwords, websites and online accounts that you use
every day, and that your loved ones will need one day. How can they avoid losing 30 years of digital photos? How do they
renew the Microsoft 365 subscription? How do they get into the life insurance account?

Not easy, is it? Hard to think of everything at the first try? This tour is here to help. No panic, no anxiety: you have
time, and what you are doing matters.

Kinlight covers what is digital: what your loved ones must sign in to, switch on or open. Your will and your papers are
not covered here. Think of a serious accident as much as of death: somebody must then keep your life running until you
come back.

### First, look around

Read the whole page once.

1. It has four **families**, the most important first, such as "Keys to everything". To help you, a family may show a
   decision tree, which says where your loved ones start.
2. Each family holds **categories**, such as "Computers". Not all categories are equally urgent, so each one has a color:
   - 🔴 start here, 🟠 important, 🟢 can wait.
   - The color is only advice: you know your life better.
3. Finally, each category holds **assistants**, such as "Open your computer". Assistants are usually short and very
   specific.

During this first visit, something will come to mind. Write it down on a sheet of paper, even if you do not know yet
whether it matters or what the answer is (what is the password of that hiking website again?). Write **what you have to
look up, never a password**.

For each account, also note what should happen to it: keep, transfer or close. If it goes on, is it free, or does
somebody have to keep paying? The assistants will help you decide.

### Then, go around again

Read the page from top to bottom, and follow the decision trees.

- Treat every 🔴 category as a "stop and read".
- For every category, not only the 🔴 ones, ask yourself: **what must I leave to my loved ones?**

When in doubt, open the assistants: they tell you what to do, marked **TODO**. If you wrote something down, well done:
you have your first entry to type in your vault.

You will need time, and you will come back to this page often. Do not be surprised if it takes two or three months to
find everything: we all have hundreds of accounts and passwords, and we do not use them all every day. For today, one
entry is enough: start with your computer.

{% capture keys %}

**The goal:** one day, your beneficiary must be able to sit at a computer, sign in to your accounts, and confirm with a
phone that they may enter. This is the most important step: if they cannot sign in, or cannot confirm, your digital
assets may never reach them.

Follow the arrows. Each number says what your beneficiary must be able to do, and what **you** do today so that it works.

<div class="tree">{% include pic.html file="keys_where_to_start.png" alt="Decision tree: can your beneficiary open your computer, then unlock your phone. The numbers are explained below." %}</div>

First question: can they open your computer? Second: can they unlock your phone? Having the device is not enough.
This is the usual path, not the only one: a carrier or an application may first ask for your email or your main
account.

1. [Open your computer](computer_owner/). Your beneficiary signs in to it, without resetting it.<br>
   **TODO:** create an entry with your user name and your password or PIN. If you usually sign in with your face or
   your finger (Windows Hello, Touch ID), they cannot: say how to sign in without them.
2. [Or use another computer](computer_other/), typically their own, to sign in to your accounts.<br>
   **TODO:** read "Main accounts" below, and create one entry for each of yours (Microsoft, Apple, Google...).
3. [Unlock your phone](#smartphones), without erasing it.<br>
   **TODO:** create an entry with its unlock code and the PIN of its SIM card.
4. [Or get your number back on another phone](#phone_lines). Your beneficiary signs in to your account on your
   carrier's website, in your name, says that the phone is lost, and orders a new SIM card. The codes sent by text
   message then arrive again. Until then, they must not cancel the line.<br>
   **TODO:** create an entry with the address of that website, your login, your password and your PUK code. Find out
   what your carrier asks for a new card. If it sends a code to the lost phone, the website will not be enough: choose
   codes by email if you can, and write what to do at the shop.
5. [Get your code application back](#signin_security). Some accounts do not send a text message: an application on your
   phone shows the code, such as Microsoft Authenticator or Google Authenticator. On a new phone, this application is
   empty, even with your number.<br>
   **TODO:** turn on the backup of the application, and write in your vault how to restore it. Put the recovery codes
   of your accounts in your vault too: each one replaces the application once.
6. [Sign in to your main accounts](#main_accounts), with the entries of your vault, and confirm with the phone.<br>
   **TODO:** check that each entry says where its code arrives: text message, application or email.
7. [Read your email](#email). Prepare your main mailbox if other accounts depend on it: they send it codes and reset
   links. Your other mailboxes are your choice.<br>
   **TODO:** create one entry for each mailbox you want to give, and say in the notes which address is the main one.
{% endcapture %}

{% capture digital %}
**The goal:** to be written.

*Decision tree: to come.*
{: .tree-slot}
{% endcapture %}

{% capture money %}
**The goal:** to be written.

*Decision tree: to come.*
{: .tree-slot}
{% endcapture %}

{% capture home %}
**The goal:** to be written.

*Decision tree: to come.*
{: .tree-slot}
{% endcapture %}

{% include assistant_list.html all=true keys=keys digital=digital money=money home=home %}
