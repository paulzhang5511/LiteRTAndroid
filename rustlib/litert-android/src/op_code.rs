//! LiteRT 算子码枚举（对应 C ABI 的 `LiteRtOpCode`）。
//!
//! 由 `litert/c/litert_op_code.h` 自动映射，数值与 C ABI 严格一致。

/// LiteRT 内置算子码。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum OpCode {
    /// `kLiteRtOpCodeTflAdd`
    TflAdd = 0,
    /// `kLiteRtOpCodeTflAveragePool2d`
    TflAveragePool2d = 1,
    /// `kLiteRtOpCodeTflConcatenation`
    TflConcatenation = 2,
    /// `kLiteRtOpCodeTflConv2d`
    TflConv2d = 3,
    /// `kLiteRtOpCodeTflDepthwiseConv2d`
    TflDepthwiseConv2d = 4,
    /// `kLiteRtOpCodeTflDepthToSpace`
    TflDepthToSpace = 5,
    /// `kLiteRtOpCodeTflDequantize`
    TflDequantize = 6,
    /// `kLiteRtOpCodeTflEmbeddingLookup`
    TflEmbeddingLookup = 7,
    /// `kLiteRtOpCodeTflFloor`
    TflFloor = 8,
    /// `kLiteRtOpCodeTflFullyConnected`
    TflFullyConnected = 9,
    /// `kLiteRtOpCodeTflHashtableLookup`
    TflHashtableLookup = 10,
    /// `kLiteRtOpCodeTflL2Normalization`
    TflL2Normalization = 11,
    /// `kLiteRtOpCodeTflL2Pool2d`
    TflL2Pool2d = 12,
    /// `kLiteRtOpCodeTflLocalResponseNormalization`
    TflLocalResponseNormalization = 13,
    /// `kLiteRtOpCodeTflLogistic`
    TflLogistic = 14,
    /// `kLiteRtOpCodeTflLshProjection`
    TflLshProjection = 15,
    /// `kLiteRtOpCodeTflLstm`
    TflLstm = 16,
    /// `kLiteRtOpCodeTflMaxPool2d`
    TflMaxPool2d = 17,
    /// `kLiteRtOpCodeTflMul`
    TflMul = 18,
    /// `kLiteRtOpCodeTflRelu`
    TflRelu = 19,
    /// `kLiteRtOpCodeTflReluN1To1`
    TflReluN1To1 = 20,
    /// `kLiteRtOpCodeTflRelu6`
    TflRelu6 = 21,
    /// `kLiteRtOpCodeTflReshape`
    TflReshape = 22,
    /// `kLiteRtOpCodeTflResizeBilinear`
    TflResizeBilinear = 23,
    /// `kLiteRtOpCodeTflRnn`
    TflRnn = 24,
    /// `kLiteRtOpCodeTflSoftmax`
    TflSoftmax = 25,
    /// `kLiteRtOpCodeTflSpaceToDepth`
    TflSpaceToDepth = 26,
    /// `kLiteRtOpCodeTflSvdf`
    TflSvdf = 27,
    /// `kLiteRtOpCodeTflTanh`
    TflTanh = 28,
    /// `kLiteRtOpCodeTflConcatEmbeddings`
    TflConcatEmbeddings = 29,
    /// `kLiteRtOpCodeTflSkipGram`
    TflSkipGram = 30,
    /// `kLiteRtOpCodeTflCall`
    TflCall = 31,
    /// `kLiteRtOpCodeTflCustom`
    TflCustom = 32,
    /// `kLiteRtOpCodeTflEmbeddingLookupSparse`
    TflEmbeddingLookupSparse = 33,
    /// `kLiteRtOpCodeTflPad`
    TflPad = 34,
    /// `kLiteRtOpCodeTflUnidirectionalSequenceRnn`
    TflUnidirectionalSequenceRnn = 35,
    /// `kLiteRtOpCodeTflGather`
    TflGather = 36,
    /// `kLiteRtOpCodeTflBatchToSpaceNd`
    TflBatchToSpaceNd = 37,
    /// `kLiteRtOpCodeTflSpaceToBatchNd`
    TflSpaceToBatchNd = 38,
    /// `kLiteRtOpCodeTflTranspose`
    TflTranspose = 39,
    /// `kLiteRtOpCodeTflMean`
    TflMean = 40,
    /// `kLiteRtOpCodeTflSub`
    TflSub = 41,
    /// `kLiteRtOpCodeTflDiv`
    TflDiv = 42,
    /// `kLiteRtOpCodeTflSqueeze`
    TflSqueeze = 43,
    /// `kLiteRtOpCodeTflUnidirectionalSequenceLstm`
    TflUnidirectionalSequenceLstm = 44,
    /// `kLiteRtOpCodeTflStridedSlice`
    TflStridedSlice = 45,
    /// `kLiteRtOpCodeTflBidirectionalSequenceRnn`
    TflBidirectionalSequenceRnn = 46,
    /// `kLiteRtOpCodeTflExp`
    TflExp = 47,
    /// `kLiteRtOpCodeTflTopkV2`
    TflTopkV2 = 48,
    /// `kLiteRtOpCodeTflSplit`
    TflSplit = 49,
    /// `kLiteRtOpCodeTflLogSoftmax`
    TflLogSoftmax = 50,
    /// `kLiteRtOpCodeTflDelegate`
    TflDelegate = 51,
    /// `kLiteRtOpCodeTflBidirectionalSequenceLstm`
    TflBidirectionalSequenceLstm = 52,
    /// `kLiteRtOpCodeTflCast`
    TflCast = 53,
    /// `kLiteRtOpCodeTflPrelu`
    TflPrelu = 54,
    /// `kLiteRtOpCodeTflMaximum`
    TflMaximum = 55,
    /// `kLiteRtOpCodeTflArgMax`
    TflArgMax = 56,
    /// `kLiteRtOpCodeTflMinimum`
    TflMinimum = 57,
    /// `kLiteRtOpCodeTflLess`
    TflLess = 58,
    /// `kLiteRtOpCodeTflNeg`
    TflNeg = 59,
    /// `kLiteRtOpCodeTflPadv2`
    TflPadv2 = 60,
    /// `kLiteRtOpCodeTflGreater`
    TflGreater = 61,
    /// `kLiteRtOpCodeTflGreaterEqual`
    TflGreaterEqual = 62,
    /// `kLiteRtOpCodeTflLessEqual`
    TflLessEqual = 63,
    /// `kLiteRtOpCodeTflSelect`
    TflSelect = 64,
    /// `kLiteRtOpCodeTflSlice`
    TflSlice = 65,
    /// `kLiteRtOpCodeTflSin`
    TflSin = 66,
    /// `kLiteRtOpCodeTflTransposeConv`
    TflTransposeConv = 67,
    /// `kLiteRtOpCodeTflSparseToDense`
    TflSparseToDense = 68,
    /// `kLiteRtOpCodeTflTile`
    TflTile = 69,
    /// `kLiteRtOpCodeTflExpandDims`
    TflExpandDims = 70,
    /// `kLiteRtOpCodeTflEqual`
    TflEqual = 71,
    /// `kLiteRtOpCodeTflNotEqual`
    TflNotEqual = 72,
    /// `kLiteRtOpCodeTflLog`
    TflLog = 73,
    /// `kLiteRtOpCodeTflSum`
    TflSum = 74,
    /// `kLiteRtOpCodeTflSqrt`
    TflSqrt = 75,
    /// `kLiteRtOpCodeTflRsqrt`
    TflRsqrt = 76,
    /// `kLiteRtOpCodeTflShape`
    TflShape = 77,
    /// `kLiteRtOpCodeTflPow`
    TflPow = 78,
    /// `kLiteRtOpCodeTflArgMin`
    TflArgMin = 79,
    /// `kLiteRtOpCodeTflFakeQuant`
    TflFakeQuant = 80,
    /// `kLiteRtOpCodeTflReduceProd`
    TflReduceProd = 81,
    /// `kLiteRtOpCodeTflReduceMax`
    TflReduceMax = 82,
    /// `kLiteRtOpCodeTflPack`
    TflPack = 83,
    /// `kLiteRtOpCodeTflLogicalOr`
    TflLogicalOr = 84,
    /// `kLiteRtOpCodeTflOneHot`
    TflOneHot = 85,
    /// `kLiteRtOpCodeTflLogicalAnd`
    TflLogicalAnd = 86,
    /// `kLiteRtOpCodeTflLogicalNot`
    TflLogicalNot = 87,
    /// `kLiteRtOpCodeTflUnpack`
    TflUnpack = 88,
    /// `kLiteRtOpCodeTflReduceMin`
    TflReduceMin = 89,
    /// `kLiteRtOpCodeTflFloorDiv`
    TflFloorDiv = 90,
    /// `kLiteRtOpCodeTflReduceAny`
    TflReduceAny = 91,
    /// `kLiteRtOpCodeTflSquare`
    TflSquare = 92,
    /// `kLiteRtOpCodeTflZerosLike`
    TflZerosLike = 93,
    /// `kLiteRtOpCodeTflFill`
    TflFill = 94,
    /// `kLiteRtOpCodeTflFloorMod`
    TflFloorMod = 95,
    /// `kLiteRtOpCodeTflRange`
    TflRange = 96,
    /// `kLiteRtOpCodeTflResizeNearestNeighbor`
    TflResizeNearestNeighbor = 97,
    /// `kLiteRtOpCodeTflLeakyRelu`
    TflLeakyRelu = 98,
    /// `kLiteRtOpCodeTflSquaredDifference`
    TflSquaredDifference = 99,
    /// `kLiteRtOpCodeTflMirrorPad`
    TflMirrorPad = 100,
    /// `kLiteRtOpCodeTflAbs`
    TflAbs = 101,
    /// `kLiteRtOpCodeTflSplitV`
    TflSplitV = 102,
    /// `kLiteRtOpCodeTflUnique`
    TflUnique = 103,
    /// `kLiteRtOpCodeTflCeil`
    TflCeil = 104,
    /// `kLiteRtOpCodeTflReverseV2`
    TflReverseV2 = 105,
    /// `kLiteRtOpCodeTflAddN`
    TflAddN = 106,
    /// `kLiteRtOpCodeTflGatherNd`
    TflGatherNd = 107,
    /// `kLiteRtOpCodeTflCos`
    TflCos = 108,
    /// `kLiteRtOpCodeTflWhere`
    TflWhere = 109,
    /// `kLiteRtOpCodeTflRank`
    TflRank = 110,
    /// `kLiteRtOpCodeTflElu`
    TflElu = 111,
    /// `kLiteRtOpCodeTflReverseSequence`
    TflReverseSequence = 112,
    /// `kLiteRtOpCodeTflMatrixDiag`
    TflMatrixDiag = 113,
    /// `kLiteRtOpCodeTflQuantize`
    TflQuantize = 114,
    /// `kLiteRtOpCodeTflMatrixSetDiag`
    TflMatrixSetDiag = 115,
    /// `kLiteRtOpCodeTflRound`
    TflRound = 116,
    /// `kLiteRtOpCodeTflHardSwish`
    TflHardSwish = 117,
    /// `kLiteRtOpCodeTflIf`
    TflIf = 118,
    /// `kLiteRtOpCodeTflWhile`
    TflWhile = 119,
    /// `kLiteRtOpCodeTflNonMaxSuppressionV4`
    TflNonMaxSuppressionV4 = 120,
    /// `kLiteRtOpCodeTflNonMaxSuppressionV5`
    TflNonMaxSuppressionV5 = 121,
    /// `kLiteRtOpCodeTflScatterNd`
    TflScatterNd = 122,
    /// `kLiteRtOpCodeTflSelectV2`
    TflSelectV2 = 123,
    /// `kLiteRtOpCodeTflDensify`
    TflDensify = 124,
    /// `kLiteRtOpCodeTflSegmentSum`
    TflSegmentSum = 125,
    /// `kLiteRtOpCodeTflBatchMatmul`
    TflBatchMatmul = 126,
    /// `kLiteRtOpCodeTflPlaceholderForGreaterOpCodeTfls`
    TflPlaceholderForGreaterOpCodeTfls = 127,
    /// `kLiteRtOpCodeTflCumsum`
    TflCumsum = 128,
    /// `kLiteRtOpCodeTflCallOnce`
    TflCallOnce = 129,
    /// `kLiteRtOpCodeTflBroadcastTo`
    TflBroadcastTo = 130,
    /// `kLiteRtOpCodeTflRfft2d`
    TflRfft2d = 131,
    /// `kLiteRtOpCodeTflConv3d`
    TflConv3d = 132,
    /// `kLiteRtOpCodeTflImag`
    TflImag = 133,
    /// `kLiteRtOpCodeTflReal`
    TflReal = 134,
    /// `kLiteRtOpCodeTflComplexAbs`
    TflComplexAbs = 135,
    /// `kLiteRtOpCodeTflHashtable`
    TflHashtable = 136,
    /// `kLiteRtOpCodeTflHashtableFind`
    TflHashtableFind = 137,
    /// `kLiteRtOpCodeTflHashtableImport`
    TflHashtableImport = 138,
    /// `kLiteRtOpCodeTflHashtableSize`
    TflHashtableSize = 139,
    /// `kLiteRtOpCodeTflReduceAll`
    TflReduceAll = 140,
    /// `kLiteRtOpCodeTflConv3dTranspose`
    TflConv3dTranspose = 141,
    /// `kLiteRtOpCodeTflVarHandle`
    TflVarHandle = 142,
    /// `kLiteRtOpCodeTflReadVariable`
    TflReadVariable = 143,
    /// `kLiteRtOpCodeTflAssignVariable`
    TflAssignVariable = 144,
    /// `kLiteRtOpCodeTflBroadcastArgs`
    TflBroadcastArgs = 145,
    /// `kLiteRtOpCodeTflRandomStandardNormal`
    TflRandomStandardNormal = 146,
    /// `kLiteRtOpCodeTflBucketize`
    TflBucketize = 147,
    /// `kLiteRtOpCodeTflRandomUniform`
    TflRandomUniform = 148,
    /// `kLiteRtOpCodeTflMultinomial`
    TflMultinomial = 149,
    /// `kLiteRtOpCodeTflGelu`
    TflGelu = 150,
    /// `kLiteRtOpCodeTflDynamicUpdateSlice`
    TflDynamicUpdateSlice = 151,
    /// `kLiteRtOpCodeTflRelu0To1`
    TflRelu0To1 = 152,
    /// `kLiteRtOpCodeTflUnsortedSegmentProd`
    TflUnsortedSegmentProd = 153,
    /// `kLiteRtOpCodeTflUnsortedSegmentMax`
    TflUnsortedSegmentMax = 154,
    /// `kLiteRtOpCodeTflUnsortedSegmentSum`
    TflUnsortedSegmentSum = 155,
    /// `kLiteRtOpCodeTflAtan2`
    TflAtan2 = 156,
    /// `kLiteRtOpCodeTflUnsortedSegmentMin`
    TflUnsortedSegmentMin = 157,
    /// `kLiteRtOpCodeTflSign`
    TflSign = 158,
    /// `kLiteRtOpCodeTflBitcast`
    TflBitcast = 159,
    /// `kLiteRtOpCodeTflBitwiseXor`
    TflBitwiseXor = 160,
    /// `kLiteRtOpCodeTflRightShift`
    TflRightShift = 161,
    /// `kLiteRtOpCodeShloLogistic`
    ShloLogistic = 162,
    /// `kLiteRtOpCodeShloAdd`
    ShloAdd = 163,
    /// `kLiteRtOpCodeShloDivide`
    ShloDivide = 164,
    /// `kLiteRtOpCodeShloMultiply`
    ShloMultiply = 165,
    /// `kLiteRtOpCodeShloMaximum`
    ShloMaximum = 166,
    /// `kLiteRtOpCodeShloReshape`
    ShloReshape = 167,
    /// `kLiteRtOpCodeShloClamp`
    ShloClamp = 168,
    /// `kLiteRtOpCodeShloConcatenate`
    ShloConcatenate = 169,
    /// `kLiteRtOpCodeShloBroadcastInDim`
    ShloBroadcastInDim = 170,
    /// `kLiteRtOpCodeShloConvolution`
    ShloConvolution = 171,
    /// `kLiteRtOpCodeShloSlice`
    ShloSlice = 172,
    /// `kLiteRtOpCodeShloCustomCall`
    ShloCustomCall = 173,
    /// `kLiteRtOpCodeShloReduce`
    ShloReduce = 174,
    /// `kLiteRtOpCodeShloAbs`
    ShloAbs = 175,
    /// `kLiteRtOpCodeShloAnd`
    ShloAnd = 176,
    /// `kLiteRtOpCodeShloCosine`
    ShloCosine = 177,
    /// `kLiteRtOpCodeShloExponential`
    ShloExponential = 178,
    /// `kLiteRtOpCodeShloFloor`
    ShloFloor = 179,
    /// `kLiteRtOpCodeShloLog`
    ShloLog = 180,
    /// `kLiteRtOpCodeShloMinimum`
    ShloMinimum = 181,
    /// `kLiteRtOpCodeShloNegate`
    ShloNegate = 182,
    /// `kLiteRtOpCodeShloOr`
    ShloOr = 183,
    /// `kLiteRtOpCodeShloPower`
    ShloPower = 184,
    /// `kLiteRtOpCodeShloRemainder`
    ShloRemainder = 185,
    /// `kLiteRtOpCodeShloRsqrt`
    ShloRsqrt = 186,
    /// `kLiteRtOpCodeShloSelect`
    ShloSelect = 187,
    /// `kLiteRtOpCodeShloSubtract`
    ShloSubtract = 188,
    /// `kLiteRtOpCodeShloTanh`
    ShloTanh = 189,
    /// `kLiteRtOpCodeShloScatter`
    ShloScatter = 190,
    /// `kLiteRtOpCodeShloCompare`
    ShloCompare = 191,
    /// `kLiteRtOpCodeShloConvert`
    ShloConvert = 192,
    /// `kLiteRtOpCodeShloDynamicSlice`
    ShloDynamicSlice = 193,
    /// `kLiteRtOpCodeShloDynamicUpdateSlice`
    ShloDynamicUpdateSlice = 194,
    /// `kLiteRtOpCodeShloPad`
    ShloPad = 195,
    /// `kLiteRtOpCodeShloIota`
    ShloIota = 196,
    /// `kLiteRtOpCodeShloGeneral`
    ShloGeneral = 197,
    /// `kLiteRtOpCodeShloWindow`
    ShloWindow = 198,
    /// `kLiteRtOpCodeShloSort`
    ShloSort = 199,
    /// `kLiteRtOpCodeShloWhile`
    ShloWhile = 200,
    /// `kLiteRtOpCodeShloGather`
    ShloGather = 201,
    /// `kLiteRtOpCodeShloTranspose`
    ShloTranspose = 202,
    /// `kLiteRtOpCodeTflDilate`
    TflDilate = 203,
    /// `kLiteRtOpCodeShloRngBitGenerator`
    ShloRngBitGenerator = 204,
    /// `kLiteRtOpCodeTflReduceWindow`
    TflReduceWindow = 205,
    /// `kLiteRtOpCodeShloComposite`
    ShloComposite = 206,
    /// `kLiteRtOpCodeShloShiftLeft`
    ShloShiftLeft = 207,
    /// `kLiteRtOpCodeShloCbrt`
    ShloCbrt = 208,
    /// `kLiteRtOpCodeShloCase`
    ShloCase = 209,
}

impl OpCode {
    /// 由 C ABI 原始整数构造；未知值返回 `None`。
    pub fn from_raw(raw: i32) -> Option<Self> {
        Some(match raw {
            0 => OpCode::TflAdd,
            1 => OpCode::TflAveragePool2d,
            2 => OpCode::TflConcatenation,
            3 => OpCode::TflConv2d,
            4 => OpCode::TflDepthwiseConv2d,
            5 => OpCode::TflDepthToSpace,
            6 => OpCode::TflDequantize,
            7 => OpCode::TflEmbeddingLookup,
            8 => OpCode::TflFloor,
            9 => OpCode::TflFullyConnected,
            10 => OpCode::TflHashtableLookup,
            11 => OpCode::TflL2Normalization,
            12 => OpCode::TflL2Pool2d,
            13 => OpCode::TflLocalResponseNormalization,
            14 => OpCode::TflLogistic,
            15 => OpCode::TflLshProjection,
            16 => OpCode::TflLstm,
            17 => OpCode::TflMaxPool2d,
            18 => OpCode::TflMul,
            19 => OpCode::TflRelu,
            20 => OpCode::TflReluN1To1,
            21 => OpCode::TflRelu6,
            22 => OpCode::TflReshape,
            23 => OpCode::TflResizeBilinear,
            24 => OpCode::TflRnn,
            25 => OpCode::TflSoftmax,
            26 => OpCode::TflSpaceToDepth,
            27 => OpCode::TflSvdf,
            28 => OpCode::TflTanh,
            29 => OpCode::TflConcatEmbeddings,
            30 => OpCode::TflSkipGram,
            31 => OpCode::TflCall,
            32 => OpCode::TflCustom,
            33 => OpCode::TflEmbeddingLookupSparse,
            34 => OpCode::TflPad,
            35 => OpCode::TflUnidirectionalSequenceRnn,
            36 => OpCode::TflGather,
            37 => OpCode::TflBatchToSpaceNd,
            38 => OpCode::TflSpaceToBatchNd,
            39 => OpCode::TflTranspose,
            40 => OpCode::TflMean,
            41 => OpCode::TflSub,
            42 => OpCode::TflDiv,
            43 => OpCode::TflSqueeze,
            44 => OpCode::TflUnidirectionalSequenceLstm,
            45 => OpCode::TflStridedSlice,
            46 => OpCode::TflBidirectionalSequenceRnn,
            47 => OpCode::TflExp,
            48 => OpCode::TflTopkV2,
            49 => OpCode::TflSplit,
            50 => OpCode::TflLogSoftmax,
            51 => OpCode::TflDelegate,
            52 => OpCode::TflBidirectionalSequenceLstm,
            53 => OpCode::TflCast,
            54 => OpCode::TflPrelu,
            55 => OpCode::TflMaximum,
            56 => OpCode::TflArgMax,
            57 => OpCode::TflMinimum,
            58 => OpCode::TflLess,
            59 => OpCode::TflNeg,
            60 => OpCode::TflPadv2,
            61 => OpCode::TflGreater,
            62 => OpCode::TflGreaterEqual,
            63 => OpCode::TflLessEqual,
            64 => OpCode::TflSelect,
            65 => OpCode::TflSlice,
            66 => OpCode::TflSin,
            67 => OpCode::TflTransposeConv,
            68 => OpCode::TflSparseToDense,
            69 => OpCode::TflTile,
            70 => OpCode::TflExpandDims,
            71 => OpCode::TflEqual,
            72 => OpCode::TflNotEqual,
            73 => OpCode::TflLog,
            74 => OpCode::TflSum,
            75 => OpCode::TflSqrt,
            76 => OpCode::TflRsqrt,
            77 => OpCode::TflShape,
            78 => OpCode::TflPow,
            79 => OpCode::TflArgMin,
            80 => OpCode::TflFakeQuant,
            81 => OpCode::TflReduceProd,
            82 => OpCode::TflReduceMax,
            83 => OpCode::TflPack,
            84 => OpCode::TflLogicalOr,
            85 => OpCode::TflOneHot,
            86 => OpCode::TflLogicalAnd,
            87 => OpCode::TflLogicalNot,
            88 => OpCode::TflUnpack,
            89 => OpCode::TflReduceMin,
            90 => OpCode::TflFloorDiv,
            91 => OpCode::TflReduceAny,
            92 => OpCode::TflSquare,
            93 => OpCode::TflZerosLike,
            94 => OpCode::TflFill,
            95 => OpCode::TflFloorMod,
            96 => OpCode::TflRange,
            97 => OpCode::TflResizeNearestNeighbor,
            98 => OpCode::TflLeakyRelu,
            99 => OpCode::TflSquaredDifference,
            100 => OpCode::TflMirrorPad,
            101 => OpCode::TflAbs,
            102 => OpCode::TflSplitV,
            103 => OpCode::TflUnique,
            104 => OpCode::TflCeil,
            105 => OpCode::TflReverseV2,
            106 => OpCode::TflAddN,
            107 => OpCode::TflGatherNd,
            108 => OpCode::TflCos,
            109 => OpCode::TflWhere,
            110 => OpCode::TflRank,
            111 => OpCode::TflElu,
            112 => OpCode::TflReverseSequence,
            113 => OpCode::TflMatrixDiag,
            114 => OpCode::TflQuantize,
            115 => OpCode::TflMatrixSetDiag,
            116 => OpCode::TflRound,
            117 => OpCode::TflHardSwish,
            118 => OpCode::TflIf,
            119 => OpCode::TflWhile,
            120 => OpCode::TflNonMaxSuppressionV4,
            121 => OpCode::TflNonMaxSuppressionV5,
            122 => OpCode::TflScatterNd,
            123 => OpCode::TflSelectV2,
            124 => OpCode::TflDensify,
            125 => OpCode::TflSegmentSum,
            126 => OpCode::TflBatchMatmul,
            127 => OpCode::TflPlaceholderForGreaterOpCodeTfls,
            128 => OpCode::TflCumsum,
            129 => OpCode::TflCallOnce,
            130 => OpCode::TflBroadcastTo,
            131 => OpCode::TflRfft2d,
            132 => OpCode::TflConv3d,
            133 => OpCode::TflImag,
            134 => OpCode::TflReal,
            135 => OpCode::TflComplexAbs,
            136 => OpCode::TflHashtable,
            137 => OpCode::TflHashtableFind,
            138 => OpCode::TflHashtableImport,
            139 => OpCode::TflHashtableSize,
            140 => OpCode::TflReduceAll,
            141 => OpCode::TflConv3dTranspose,
            142 => OpCode::TflVarHandle,
            143 => OpCode::TflReadVariable,
            144 => OpCode::TflAssignVariable,
            145 => OpCode::TflBroadcastArgs,
            146 => OpCode::TflRandomStandardNormal,
            147 => OpCode::TflBucketize,
            148 => OpCode::TflRandomUniform,
            149 => OpCode::TflMultinomial,
            150 => OpCode::TflGelu,
            151 => OpCode::TflDynamicUpdateSlice,
            152 => OpCode::TflRelu0To1,
            153 => OpCode::TflUnsortedSegmentProd,
            154 => OpCode::TflUnsortedSegmentMax,
            155 => OpCode::TflUnsortedSegmentSum,
            156 => OpCode::TflAtan2,
            157 => OpCode::TflUnsortedSegmentMin,
            158 => OpCode::TflSign,
            159 => OpCode::TflBitcast,
            160 => OpCode::TflBitwiseXor,
            161 => OpCode::TflRightShift,
            162 => OpCode::ShloLogistic,
            163 => OpCode::ShloAdd,
            164 => OpCode::ShloDivide,
            165 => OpCode::ShloMultiply,
            166 => OpCode::ShloMaximum,
            167 => OpCode::ShloReshape,
            168 => OpCode::ShloClamp,
            169 => OpCode::ShloConcatenate,
            170 => OpCode::ShloBroadcastInDim,
            171 => OpCode::ShloConvolution,
            172 => OpCode::ShloSlice,
            173 => OpCode::ShloCustomCall,
            174 => OpCode::ShloReduce,
            175 => OpCode::ShloAbs,
            176 => OpCode::ShloAnd,
            177 => OpCode::ShloCosine,
            178 => OpCode::ShloExponential,
            179 => OpCode::ShloFloor,
            180 => OpCode::ShloLog,
            181 => OpCode::ShloMinimum,
            182 => OpCode::ShloNegate,
            183 => OpCode::ShloOr,
            184 => OpCode::ShloPower,
            185 => OpCode::ShloRemainder,
            186 => OpCode::ShloRsqrt,
            187 => OpCode::ShloSelect,
            188 => OpCode::ShloSubtract,
            189 => OpCode::ShloTanh,
            190 => OpCode::ShloScatter,
            191 => OpCode::ShloCompare,
            192 => OpCode::ShloConvert,
            193 => OpCode::ShloDynamicSlice,
            194 => OpCode::ShloDynamicUpdateSlice,
            195 => OpCode::ShloPad,
            196 => OpCode::ShloIota,
            197 => OpCode::ShloGeneral,
            198 => OpCode::ShloWindow,
            199 => OpCode::ShloSort,
            200 => OpCode::ShloWhile,
            201 => OpCode::ShloGather,
            202 => OpCode::ShloTranspose,
            203 => OpCode::TflDilate,
            204 => OpCode::ShloRngBitGenerator,
            205 => OpCode::TflReduceWindow,
            206 => OpCode::ShloComposite,
            207 => OpCode::ShloShiftLeft,
            208 => OpCode::ShloCbrt,
            209 => OpCode::ShloCase,
            _ => return None,
        })
    }

    /// 转换为 C ABI 原始整数。
    pub const fn as_raw(self) -> i32 {
        self as i32
    }
}
