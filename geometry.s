	.def	@feat.00;
	.scl	3;
	.type	0;
	.endef
	.globl	@feat.00
@feat.00 = 0
	.file	"geometry.6ad888c35bf3cde7-cgu.0"
	.def	_ZN66_$LT$geometry..RotationMatrix$u20$as$u20$core..ops..arith..Add$GT$3add17h6f80ccc473152cddE;
	.scl	2;
	.type	32;
	.endef
	.section	.text,"xr",one_only,_ZN66_$LT$geometry..RotationMatrix$u20$as$u20$core..ops..arith..Add$GT$3add17h6f80ccc473152cddE,unique,0
	.globl	_ZN66_$LT$geometry..RotationMatrix$u20$as$u20$core..ops..arith..Add$GT$3add17h6f80ccc473152cddE
	.p2align	4
_ZN66_$LT$geometry..RotationMatrix$u20$as$u20$core..ops..arith..Add$GT$3add17h6f80ccc473152cddE:
	movq	%rcx, %rax
	vmovaps	(%rdx), %ymm0
	vaddps	(%r8), %ymm0, %ymm0
	vmovaps	%ymm0, (%rcx)
	vmovaps	32(%rdx), %ymm0
	vaddps	32(%r8), %ymm0, %ymm0
	vmovaps	%ymm0, 32(%rcx)
	vzeroupper
	retq

