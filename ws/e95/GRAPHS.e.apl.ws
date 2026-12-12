⍝ sw-apl2 workspace. Re-executable APL2: loading it runs it.
⍝!MODES (E)
⍝!SAVED 2026-12-11 18.00.00 (GMT)
⍝!SOURCE sw-apl -- written for this repository. MIT, (c) 2026 Michael A Wright.
⍝ GRAPHS: line graphs, bar and column charts and pie charts on the
⍝ 3279's graphics field, through AP 126. Its functions do what the
⍝ APL2 GRAPHPAK guide (SH21-1074-02) says GRAPHPAK's functions of the
⍝ same names do; none of IBM's code is copied (docs/mode-e.md).
⎕IO←1
⎕CT←1E¯13
⎕PP←10
⎕RL←16807
svp←10 7 96 69
w←⍳0
av←4 2 1 6 5 3 7
bw←0.8
cw←10 7 96 69
st←10 10
∇DESCRIBE
'GRAPHS -- PLOTS AND CHARTS ON THE GRAPHICS FIELD, AFTER GRAPHPAK.'
'PLOT DATA        A LINE GRAPH: Y-VALUES, A MATRIX OF X AND Y COLUMNS,'
'                 OR GRAPHS JOINED: PLOT Y1 AND Y2 VS X.'
'C SPLOT DATA     PLOT, CONTROLLED: A NO AXES, L LABELS, S THE WINDOW W.'
'C CHART DATA     COLUMNS, OR BARS WITH B; G GROUPED, F FILLED, L, A.'
'C PIECHART DATA  A PIE: F FILLED, P PERCENTAGES, N THE VALUES.'
'P TITLE TEXT     A TITLE CENTERED AT P, IN THE GRAPH''S OWN UNITS.'
'P LBLX LABELS    LABELS UNDER THE X-AXIS AT P (0: THE NUMBERS IN P).'
'P LBLY LABELS    LABELS LEFT OF THE Y-AXIS AT P.'
'USE COLORS       THE COLORS GRAPHS ARE DRAWN IN, 1 TO 7.'
'VIEW, ERASE      SHOW THE GRAPHICS FIELD; CLEAR IT.'
'RESTORE          SVP, W, AV AND BW AS THEY WERE.'
∇ 2026-12-11 18.00.00 (GMT)
∇RESTORE
svp←10 7 96 69 ⋄ w←⍳0 ⋄ av←4 2 1 6 5 3 7 ⋄ bw←0.8 ⋄ cw←svp ⋄ st←10 10
∇ 2026-12-11 18.00.00 (GMT)
∇ERASE
∆START ⋄ ∆GS 503
∇ 2026-12-11 18.00.00 (GMT)
∇VIEW
∆START ⋄ ∆GS 101
∇ 2026-12-11 18.00.00 (GMT)
∇USE R
→(0=⍴,R)/DF
av←,R ⋄ →0
DF:av←4 2 1 6 5 3 7
∇ 2026-12-11 18.00.00 (GMT)
∇PLOT R
('L',(4=⍴w)/'S') SPLOT R
∇ 2026-12-11 18.00.00 (GMT)
∇C SPLOT R;E;G;N;P;I;O;AX;AY;X;Y;lb
∆START
E←∆ENC R
G←E[1] ⋄ N←E[1+⍳G] ⋄ P←(1+G)↓E
AX←⍳0 ⋄ AY←⍳0 ⋄ I←1 ⋄ O←0
ALL:→(I>G)/WIN
AX←AX,P[O+⍳N[I]] ⋄ AY←AY,P[O+N[I]+⍳N[I]]
O←O+2×N[I] ⋄ I←I+1 ⋄ →ALL
WIN:AX ∆WINDOW AY
lb←'L'∊C
→('A'∊C)/LINES
∆AXES
LINES:I←1 ⋄ O←0
ONE:→(I>G)/SHOW
∆COL av[1+(⍴av)|I-1]
X←∆VX P[O+⍳N[I]] ⋄ Y←∆VY P[O+N[I]+⍳N[I]]
∆GS 509,X[1],Y[1],510,(N[I]-1),(1↓X),1↓Y
O←O+2×N[I] ⋄ I←I+1 ⋄ →ONE
SHOW:∆GS 601
∇ 2026-12-11 18.00.00 (GMT)
∇Z←Y VS X;G;N;E
→(2=⍴⍴Y)/COLS
Y←((⍴Y),1)⍴Y
COLS:N←1↑⍴Y ⋄ G←1↓⍴Y
→(2=⍴⍴X)/PTS
X←⍉(G,N)⍴X
PTS:E←G,(G⍴N),,((G,N)⍴,⍉X),(G,N)⍴,⍉Y
Z←(1 1,⍴E)⍴E
∇ 2026-12-11 18.00.00 (GMT)
∇Z←A AND B;GA;GB
B←∆ENC B
→(1≠⍴⍴A)/ENC
→(B[2]≠⍴A)/ENC
A←A VS B[(1+B[1])+⍳B[2]]
ENC:A←∆ENC A
GA←A[1] ⋄ GB←B[1]
Z←(GA+GB),(GA↑1↓A),(GB↑1↓B),((1+GA)↓A),(1+GB)↓B
Z←(1 1,⍴Z)⍴Z
∇ 2026-12-11 18.00.00 (GMT)
∇C CHART R;NR;NC;V;I;J;base;Hz;Fl;Ed;lb
∆START
→(2=⍴⍴R)/SHAPED
R←((⍴R),1)⍴R
SHAPED:NR←(⍴R)[1] ⋄ NC←(⍴R)[2]
Hz←'B'∊C ⋄ Fl←∨/'Ff'∊C ⋄ Ed←'f'∊C ⋄ lb←'L'∊C
→('G'∊C)/GROUPED
V←∆LIMITS 0,+/R ⋄ →SCALE
GROUPED:V←∆LIMITS 0,,R
SCALE:cw←0.5,V[1],(NR+0.5),V[2] ⋄ st←1,V[3]
→Hz/ACROSS
→BARS
ACROSS:cw←V[1],0.5,V[2],NR+0.5 ⋄ st←V[3],1
BARS:→('A'∊C)/DRAW
∆AXES
DRAW:I←1
ROW:→(I>NR)/SHOW
J←1 ⋄ base←0
COL:→(I>NR)/SHOW
→(J>NC)/NEXT
∆COL av[1+(⍴av)|J-1]
→('G'∊C)/SIDE
∆BAR (I-bw÷2),(I+bw÷2),base,base+R[I;J]
base←base+R[I;J] ⋄ J←J+1 ⋄ →COL
SIDE:∆BAR ((I-bw÷2)+(J-1)×bw÷NC),((I-bw÷2)+J×bw÷NC),0,R[I;J]
J←J+1 ⋄ →COL
NEXT:I←I+1 ⋄ →ROW
SHOW:∆GS 601
∇ 2026-12-11 18.00.00 (GMT)
∇C PIECHART R;CX;CY;RD;T;A0;A1;I;K;A;X;Y;M;S
∆START
cw←svp ⋄ st←10 10
CX←0.5×svp[1]+svp[3] ⋄ CY←0.5×svp[2]+svp[4]
RD←0.4×(svp[3]-svp[1])⌊svp[4]-svp[2]
T←+/R ⋄ A0←0 ⋄ I←1
SLICE:→(I>⍴R)/SHOW
A1←A0+○2×R[I]÷T
K←1⌈⌈(A1-A0)÷0.05
A←A0+(A1-A0)×(0,⍳K)÷K
X←CX+RD×2○A ⋄ Y←CY+RD×1○A
∆COL av[1+(⍴av)|I-1]
→(∨/'Ff'∊C)/FILL
∆GS 509,CX,CY,510,(K+2),(X,CX),Y,CY ⋄ →LABEL
FILL:∆GS 501 0,509,CX,CY,510,(K+1),X,Y,504
LABEL:M←0.5×A0+A1 ⋄ S←''
→(~'P'∊C)/VALUE
S←(∆FMT 100×R[I]÷T),'%'
VALUE:→(~∨/'LN'∊C)/WRITE
S←S,((0<⍴S)/' '),∆FMT R[I]
WRITE:→(0=⍴S)/NEXT
∆COL 7
S ∆TEXT ((CX+1.25×RD×2○M)-0.625×⍴S),(CY+1.25×RD×1○M)-1.1
NEXT:A0←A1 ⋄ I←I+1 ⋄ →SLICE
SHOW:∆GS 601
∇ 2026-12-11 18.00.00 (GMT)
∇P TITLE C
∆START ⋄ ∆COL 7
C←,C
C ∆TEXT ((∆VX P[1])-0.625×⍴C),(∆VY P[2])-1.1
∆GS 601
∇ 2026-12-11 18.00.00 (GMT)
∇P LBLX R;I;Y0
∆START ⋄ ∆COL 7
Y0←cw[2]⌈0⌊cw[4] ⋄ I←1
EACH:→(I>⍴P)/SHOW
(R ∆LBL P,I) ∆UNDER P[I],Y0
I←I+1 ⋄ →EACH
SHOW:∆GS 601
∇ 2026-12-11 18.00.00 (GMT)
∇P LBLY R;I;X0
∆START ⋄ ∆COL 7
X0←cw[1]⌈0⌊cw[3] ⋄ I←1
EACH:→(I>⍴P)/SHOW
(R ∆LBL P,I) ∆LEFT X0,P[I]
I←I+1 ⋄ →EACH
SHOW:∆GS 601
∇ 2026-12-11 18.00.00 (GMT)
∇∆START
→(2=⎕SVO 'CTLGP')/SHARED
∆S←126 ⎕SVO 2 5⍴'CTLGPDATGP'
SHARED:CTLGP←513 0 100 0 71.2
∇ 2026-12-11 18.00.00 (GMT)
∇∆GS R
CTLGP←R
∇ 2026-12-11 18.00.00 (GMT)
∇∆COL C
∆GS 514,C
∇ 2026-12-11 18.00.00 (GMT)
∇T ∆TEXT XY
DATGP←,T
∆GS 502,XY,⍴,T
∇ 2026-12-11 18.00.00 (GMT)
∇Z←∆VX X
Z←svp[1]+(svp[3]-svp[1])×(X-cw[1])÷cw[3]-cw[1]
∇ 2026-12-11 18.00.00 (GMT)
∇Z←∆VY Y
Z←svp[2]+(svp[4]-svp[2])×(Y-cw[2])÷cw[4]-cw[2]
∇ 2026-12-11 18.00.00 (GMT)
∇E←∆ENC R
→(3=⍴⍴R)/DONE
→(2=⍴⍴R)/MAT
R←R VS ⍳⍴R ⋄ →DONE
MAT:R←(0 1↓R) VS R[;1]
DONE:E←,R
∇ 2026-12-11 18.00.00 (GMT)
∇Z←∆STEP R;P;B
P←10*⌊10⍟R÷5
B←7≥R÷P×1 2 5 10
Z←P×(1 2 5 10)[B⍳1]
∇ 2026-12-11 18.00.00 (GMT)
∇Z←∆LIMITS V;L;H;S
L←⌊/V ⋄ H←⌈/V
→(L<H)/SPAN
L←L-1 ⋄ H←H+1
SPAN:S←∆STEP H-L
Z←(S×⌊L÷S),(S×⌈H÷S),S
∇ 2026-12-11 18.00.00 (GMT)
∇AX ∆WINDOW AY;LX;LY
→((4=⍴w)∧'S'∊C)/GIVEN
LX←∆LIMITS AX ⋄ LY←∆LIMITS AY
cw←LX[1],LY[1],LX[2],LY[2] ⋄ st←LX[3],LY[3] ⋄ →0
GIVEN:cw←w ⋄ st←(∆STEP w[3]-w[1]),∆STEP w[4]-w[2]
∇ 2026-12-11 18.00.00 (GMT)
∇∆AXES;X0;Y0;T;I
∆COL 7
Y0←cw[2]⌈0⌊cw[4] ⋄ X0←cw[1]⌈0⌊cw[3]
∆GS 509,(∆VX cw[1]),(∆VY Y0),506,(∆VX cw[3]),∆VY Y0
∆GS 509,(∆VX X0),(∆VY cw[2]),506,(∆VX X0),∆VY cw[4]
T←st[1]×(⌈cw[1]÷st[1])+0,⍳⌊(cw[3]÷st[1])-⌈cw[1]÷st[1] ⋄ I←1
TX:→(I>⍴T)/YS
∆GS 509,(∆VX T[I]),(∆VY Y0),506,(∆VX T[I]),(∆VY Y0)-1
→(~lb)/NX
(∆FMT T[I]) ∆UNDER T[I],Y0
NX:I←I+1 ⋄ →TX
YS:T←st[2]×(⌈cw[2]÷st[2])+0,⍳⌊(cw[4]÷st[2])-⌈cw[2]÷st[2] ⋄ I←1
TY:→(I>⍴T)/0
∆GS 509,(∆VX X0),(∆VY T[I]),506,((∆VX X0)-1),∆VY T[I]
→(~lb)/NY
(∆FMT T[I]) ∆LEFT X0,T[I]
NY:I←I+1 ⋄ →TY
∇ 2026-12-11 18.00.00 (GMT)
∇∆BAR Q;X;Y;T
X←Q[1 2 2 1] ⋄ Y←Q[3 3 4 4]
→(~Hz)/UP
T←X ⋄ X←Y ⋄ Y←T
UP:X←∆VX X ⋄ Y←∆VY Y
→(~Fl)/EDGE
∆GS 501 0,509,X[1],Y[1],510 3,(1↓X),(1↓Y),504
→(~Ed)/0
∆COL 7
EDGE:∆GS 509,X[1],Y[1],510 4,(1↓X),X[1],(1↓Y),Y[1]
∇ 2026-12-11 18.00.00 (GMT)
∇S ∆UNDER Q
S ∆TEXT ((∆VX Q[1])-0.625×⍴S),(∆VY Q[2])-3.6
∇ 2026-12-11 18.00.00 (GMT)
∇S ∆LEFT Q
S ∆TEXT ((∆VX Q[1])-1.5+1.25×⍴S),(∆VY Q[2])-1.1
∇ 2026-12-11 18.00.00 (GMT)
∇Z←R ∆LBL PI;B;I
I←↑¯1↑PI
→(~(,R)≡,0)/TEXT
Z←∆FMT PI[I] ⋄ →0
TEXT:→(2=⍴⍴R)/ROWS
B←R='⌶'
Z←(((+\B)=I-1)∧~B)/R ⋄ →0
ROWS:Z←R[I;] ⋄ Z←(-+/∧\⌽Z=' ')↓Z
∇ 2026-12-11 18.00.00 (GMT)
∇Z←∆FMT N;F;I;D
F←⌊0.5+100×|N
I←⌊F÷100 ⋄ F←100|F
D←1++/I≥10*⍳9
Z←'0123456789'[1+(D⍴10)⊤I]
→(F=0)/SIGN
Z←Z,'.','0123456789'[1+10 10⊤F]
Z←(-+/∧\⌽Z='0')↓Z
SIGN:Z←((N<0)/'¯'),Z
∇ 2026-12-11 18.00.00 (GMT)
