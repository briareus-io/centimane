# Start your product knowledge base

Pick something about your software that the next contributor should be able to look up. It could
be a constraint buried in source code, an outcome you want for users, or a design decision for
an upcoming change. Start in whichever Product layer fits what you know today.

If this is your first session, [install Centimane](install.md) and ask Adopt to prepare Product
in your project and check model selection for your host. If you already use several Product
bundles, tell Orchestrate which product or component you are describing.

## You have sources to draw from

Choose a piece of source code, an existing guide, a design note, or an external source such as a
protocol specification. Give Orchestrate its path or URL and a question to focus ingestion.
For example, if you are picking up an existing file reader, you might ask:

> Use Ingest to document which file versions our reader supports. Use the reader implementation,
> its tests, and the format specification at these locations. Link each claim to its source and
> flag any difference between what the specification allows and what our reader handles.

Review the resulting Product entry. A contributor should be able to tell which behavior the code
demonstrates and which constraints come from the external specification.

## You know what you want the software to do

Start with intent. Describe who will use the software, what they are trying to do, and why it
matters. Ask Orchestrate to use Elicit to clarify the outcome with you. For example:

> People opening older project files need to know whether they can safely edit them. Help me
> define what success looks like for those users. Record the intent we agree on in Product and
> keep the unresolved questions visible.

## You are changing an architecture or technical design

Start at the decision you are making. Identify the component or interface, describe the current
design, and say how you want it to change. For example:

> We want to move file-version detection from each reader into a shared parser. Use Refine to
> describe the proposed responsibility change in Architecture and the parser interface in
> Technical Design. Link the existing compatibility requirements and flag any the proposal affects.

Review the proposal before treating it as an agreed design. Keeping today's implementation and
the proposed change distinguishable helps someone using the entry decide what to build next.

## Check what the next contributor will find

Ask for the bundle ID and concept ID of the entry you created or updated. In a fresh session in
the same project, substitute those IDs and run:

```sh
okf --bundle-id BUNDLE_ID show CONCEPT_ID
```

Can you recover the decision, its status, and the sources or related decisions that explain it?
Use that entry as the source of truth when planning work. When the team changes the decision,
update it there and check which designs and assignments depend on it.
