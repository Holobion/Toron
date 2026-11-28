# About Toron

Toron comes from the French verb *toronner*: to twist strands together into a
rope. The app helps you weave the main thread of your life out of many strands
(ideas, projects, studies, personal life) so that it holds together instead of
fraying.

This document explains **why** Toron exists, **how** it works and the
**philosophy** behind its design. For what is built today, see the
[README](../README.md); for what comes next and in which order, see the
[roadmap](ROADMAP.md).

## Why

Most todo apps are good at storing tasks and bad at helping you do them. They
fill up, become anxious walls of overdue items, and leave the hard part to the
user: deciding what to do now, planning a realistic week, starting, staying
focused, and remembering where you stopped.

Toron is built around three goals:

1. **Avoid procrastination.** Spread the workload over the week, guide you into
   focus, measure what works and adapt the workload to your real productivity,
   without burnout.
2. **Keep a clear overview.** See today, this week, next week and the coming
   months in one place, which lowers stress and improves time management.
3. **Stay on the current task.** The task in progress is always visible, with
   its timer, checklist and activity log.

## Philosophy

**The heart of Toron is a fluid workflow and automation that makes good
practices the easy path.** You never have to remember a method: at each step,
Toron proposes the next action, prefills what it can infer and asks only for
what it cannot guess. Good habits (planning, focusing, reviewing, writing down
where you stopped) happen because they are the shortest path, not because of
discipline.

### Principles

- **Fluid workflow first.** Every screen ends with an obvious next step that
  leads into the following one. A feature that breaks the flow, or adds a step
  without a clear payoff, is redesigned before it ships.
- **Automation nudges, the user decides.** Toron proposes placements, follow-up
  tasks, carry-overs, priorities and resume slots; you confirm in one action.
  Nothing important changes silently, and every automation can be undone.
- **Ask at the right moment.** Missing details are requested when they matter
  and you have the context: quick captures are completed during the daily and
  weekly planning, and the state of a task is recorded right when it is
  finished or stopped.
- **Fast capture.** Creating a task or an idea takes one action: a title, done.
  Everything else can wait for triage.
- **Calm main view.** The home screen never shows everything. The backlog only
  appears while planning, never on the home screen.
- **Every task gets a moment.** A task is due before a date, fixed at a time,
  placed in a time window, or explicitly "whenever possible".
- **Progress lives on the task.** Notes, research and progress are activity
  entries on the task they belong to, not a separate journal.
- **Intent-driven navigation.** Main actions answer intents: *I have an idea*,
  *what should I do now?*, *I work on this project*, *I am done*.
- **Local-first and private.** Everything works offline and syncs across
  devices when online. Each user's data is isolated.

## How it works

### The core loop

Toron is organized as a loop. Each step lists what you do and what Toron
automates for you.

| Step | You | Toron |
| --- | --- | --- |
| Capture | Type a title, anywhere, anytime | Reads `@project`, `#label`, dates and times; anything missing is left for triage instead of blocking the capture |
| Triage | Complete project, priority, estimate and "when" | Lists new and incomplete items during the planning rituals, highlights missing fields, suggests values |
| Plan the week | Give each project a time budget | Shows fixed events and deadlines, places project periods around them, warns when a budget is not placed or overbooked |
| Plan the day | Pick tomorrow's tasks and the most important one | Brings back leftovers, suggests tasks from tomorrow's periods and deadlines, places them on the day, warns about overload |
| Focus | Start a task | Runs the focus ritual and the timer, and adapts the Today view to the current project |
| Close or stop | Say how it went | Compares the result with the task's objective, keeps a note on the exact state, proposes a resume slot and a follow-up task linked to the original |
| Review | Look back at the day or week | Gathers statistics, slipped tasks and notes, and feeds them into the next planning |

### Key ideas

- **Two planning levels.** The week is planned in *time*, not in tasks: you
  decide how many hours each project deserves, around the events and deadlines
  that already exist. Tasks are only chosen the evening before, when you know
  what is realistic.
- **Project periods.** Your week is made of blocks of time given to a project
  (for example "Toron, Saturday 14:00–18:00"). During a block, the right tasks
  are proposed first.
- **A Today view that follows the current block.** During a project block, the
  page takes the project's colour, new captures go into that project by
  default, its kanban is one click away, and other projects are folded away and
  muted until the block ends.
- **Rituals.** Short guided moments (evening review and next-day planning,
  Sunday weekly planning, end-of-task check-in) do the organizing work with you
  in a few minutes.
- **Follow-up tasks.** When a task ends with work left, the rest becomes a new
  task prefilled from the original and linked to it, so the thread is never
  lost.
- **Agile when you need it.** Projects can use user stories, sprints with a
  workload capacity, milestones and a kanban board, without cluttering the
  daily view.

## Platforms

Web first, then Linux, Windows and iOS desktop and mobile builds from the same
Rust code base (Dioxus).

## Origins

Toron is based on the author's design notes and notebook sketches, and is part
of the Holobion family of tools.
