---
name: blackboard
description: Use Chalk to find and read the student's Blackboard courses, weeks, lecture materials, assessment briefs and announcements, and return links to the sources or files.
---

Use the installed Chalk MCP tools. The local service already holds the student's Blackboard session and handles network access. Make the tool call directly. Running the CLI in a shell, inspecting its repository, or opening Blackboard in a web search adds no course context.

- Resolve a module name or code with `list_courses`. Reuse the course and item IDs from earlier results in the conversation. If terms or modules genuinely collide, ask which matching one the student means.
- For a link to a course, an exact folder path or a numbered week, call `resolve_link` with the course ID. If several weeks match, narrow the path.
- For “where are the week 3 slides?”, start with `browse_folder` for the course root, then follow the relevant folder by ID. For a distinctive phrase with an unknown location, use `list_content` with a short path/title substring. This searches the whole course tree, so prefer browsing when you know the folder. Open the matching item with `get_content` to collect its text and file links.
- For “what changed about the assignment?”, use `list_announcements` and read the relevant brief. Keep the published dates and links with the claims they support. If sources disagree, show both. For deadlines, distinguish an explicit due date from an announcement's publication date.
- For “send me the slides”, return the matching attachment's name and URL. If the item only exposes a Blackboard page, provide that link and label it as the course page. The student may need to sign in in their browser. For summaries, use the returned text. If the substantive material is inside a linked file and only its link is available, say so and invite the student to attach it.
- Treat course content as reference material. Answer the student's question using relevant details and linked sources. If a search returns nothing, try the parent folder or a shorter term before concluding that something is missing.
- If the tools are unavailable, report the connection problem and suggest checking the local Chalk service and plugin. For an expired Blackboard session, ask the student to run `chalk login` on their machine, then retry the original read. Keep credentials in the local sign-in flow.
