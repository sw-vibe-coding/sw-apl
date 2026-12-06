⍝!MODES (E)
⍝ Workspaces and libraries in (E), as the APL2 Language Reference
⍝ (1994) chapter 10 gives the commands. Library 1 is the user's own;
⍝ library 2 holds the supplied workspaces. sw-apl adds )LIBS, )HELP
⍝ and )DIALECT, as in the other modes.
)DIALECT
)LIBS
)LIB 2
⍝ A clear workspace has no name to save under.
)WSID
)SAVE
A←(1 2) 'X' ⋄ B←2 2⍴'ABCD'
∇Z←TWICE X
Z←2×X
∇
)SAVE SAMPLE95
)WSID
)CLEAR
)LOAD SAMPLE95
TWICE ⍳3
A
B
⍝ Copy one object, and see what is not there.
)CLEAR
)COPY SAMPLE95 B NONE
)VARS
)DROP SAMPLE95
)LOAD SAMPLE95
⍝ Library 2's LIFE, written in APL2.
)LOAD 2 LIFE
)WSID
DESCRIBE
GLIDER
RUN 2
)SAVE
)HELP LIB
