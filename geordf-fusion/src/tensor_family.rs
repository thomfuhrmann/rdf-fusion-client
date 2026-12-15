use a5_geozarr::query::CoordValues;
use bytemuck::{NoUninit, Pod, try_cast_slice};
use core::fmt;
use datafusion::arrow::array::{
    Array, ArrowNativeTypeOp, ArrowPrimitiveType, BooleanBuilder, GenericBinaryBuilder, ListArray,
};
use datafusion::arrow::array::{
    ArrayRef, AsArray, BinaryArray, BooleanArray, LargeBinaryArray, LargeBinaryBuilder,
    ListBuilder, NullBufferBuilder, StringArray, StructArray, UInt8Array, UInt8Builder,
    UInt64Builder,
};
use datafusion::arrow::datatypes::{DataType, Field, Fields, UInt64Type};
use datafusion::arrow::error::ArrowError;
use ndarray::{ArrayBase, Data, Dimension};
use oxrdf::NamedNodeRef;
use rdf_fusion::common::AResult;
use rdf_fusion::encoding::plain_term::PlainTermArray;
use rdf_fusion::encoding::typed_family::{FamilyArray, TypeClaim, TypedFamily, TypedFamilyId};
use serde::Serialize;
use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};
use std::error::Error;
use std::fmt::{Debug, Display, Formatter};
use std::sync::{Arc, LazyLock};

/// Family of `https://w3id.org/rdf-tensor/vocab#DataTensor`
///
/// # Layout
///
/// The layout of the tensor family is a struct array with the following fields
/// - A type id which indicates which of the primitive values are used
/// - A shape field
/// - A values field

const TENSOR_LITERAL_URI: &'static str = "https://w3id.org/rdf-tensor/vocab#DataTensor";

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct TensorFamily {}

static TENSOR_FIELDS: LazyLock<Fields> = LazyLock::new(|| {
    vec![
        Field::new("data_type", DataType::UInt8, false),
        Field::new(
            "shape",
            DataType::List(Field::new("item", DataType::UInt64, false).into()),
            false,
        ),
        Field::new("values", DataType::LargeBinary, false),
    ]
    .into()
});

static DATA_TYPE: LazyLock<DataType> = LazyLock::new(|| DataType::Struct(TENSOR_FIELDS.clone()));

static CLAIM: LazyLock<TypeClaim> = LazyLock::new(|| {
    let mut types = BTreeSet::new();
    let nn = NamedNodeRef::new(TENSOR_LITERAL_URI).unwrap();
    types.insert(nn.into());
    TypeClaim::Literal(types)
});

impl TensorFamily {
    pub fn fields() -> &'static Fields {
        &TENSOR_FIELDS
    }
}

impl TypedFamily for TensorFamily {
    type Array = TensorFamilyArray;

    const FAMILY_ID: TypedFamilyId = TypedFamilyId::Extension("rdf-fusion.tensor");

    fn data_type() -> &'static DataType {
        &DATA_TYPE
    }

    fn claim() -> &'static TypeClaim {
        &CLAIM
    }

    fn create_array_from_plain_term(array: &PlainTermArray) -> AResult<TensorFamilyArray> {
        // validate_input(array)?;

        // let parts = array.as_parts();
        // let len = parts.struct_array.len();

        // let mut dt_types = UInt8Builder::with_capacity(len);
        // let mut dt_ts_values = Decimal128Builder::with_capacity(len)
        //     .with_precision_and_scale(Decimal::PRECISION, Decimal::SCALE)
        //     .expect("Valid precision and scale");
        // let mut dt_ts_offsets = Int16Builder::with_capacity(len);

        // for i in 0..len {
        //     let datatype = parts.data_type.value(i);
        //     let value = parts.value.value(i);

        //     let literal =
        //         LiteralRef::new_typed_literal(value, NamedNodeRef::new_unchecked(datatype));
        //     let typed_value = TypedValueRef::try_from(literal).ok();

        //     match typed_value {
        //         Some(TypedValueRef::DateTimeLiteral(dt)) => {
        //             dt_types.append_value(DateTimeFamily::DATE_TIME_TYPE_ID);
        //             dt_ts_values
        //                 .append_value(i128::from_be_bytes(dt.timestamp().value().to_be_bytes()));
        //             dt_ts_offsets.append_option(dt.timestamp().offset().map(|o| o.in_minutes()));
        //         }
        //         Some(TypedValueRef::DateLiteral(d)) => {
        //             dt_types.append_value(DateTimeFamily::DATE_TYPE_ID);
        //             dt_ts_values
        //                 .append_value(i128::from_be_bytes(d.timestamp().value().to_be_bytes()));
        //             dt_ts_offsets.append_option(d.timestamp().offset().map(|o| o.in_minutes()));
        //         }
        //         Some(TypedValueRef::TimeLiteral(t)) => {
        //             dt_types.append_value(DateTimeFamily::TIME_TYPE_ID);
        //             dt_ts_values
        //                 .append_value(i128::from_be_bytes(t.timestamp().value().to_be_bytes()));
        //             dt_ts_offsets.append_option(t.timestamp().offset().map(|o| o.in_minutes()));
        //         }
        //         _ => {
        //             dt_types.append_null();
        //             dt_ts_values.append_null();
        //             dt_ts_offsets.append_null();
        //         }
        //     }
        // }

        // let res_array = DateTimeArrayBuilder::new(
        //     dt_types.finish(),
        //     dt_ts_values.finish(),
        //     dt_ts_offsets.finish(),
        // )
        // .finish()?;

        // return Ok(DateTimeFamilyArray::from_array_unchecked(res_array));

        // /// Validates whether the input contains terms that are not claimed by this family.
        // fn validate_input(array: &PlainTermArray) -> Result<(), ArrowError> {
        //     let parts = array.as_parts();
        //     for i in 0..parts.struct_array.len() {
        //         if parts.struct_array.is_null(i) {
        //             return Err(ArrowError::InvalidArgumentError(
        //                 "Null value in PlainTermArray".to_string(),
        //             ));
        //         }
        //         let term_type = PlainTermType::try_from(parts.term_type.value(i)).unwrap();
        //         if term_type != PlainTermType::Literal {
        //             return Err(ArrowError::InvalidArgumentError(
        //                 "Not a literal".to_string(),
        //             ));
        //         }
        //         let datatype = parts.data_type.value(i);
        //         if !CLAIM.is_responsible_for_datatype(datatype) {
        //             return Err(ArrowError::InvalidArgumentError(format!(
        //                 "Wrong datatype: {datatype}"
        //             )));
        //         }
        //     }
        //     Ok(())
        // }
        todo!()
    }
}

impl Debug for TensorFamily {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(Self::FAMILY_ID.as_str())
    }
}

pub trait NdArrow {
    /// The corresponding Arrow primitive type.
    type ArrowType: ArrowPrimitiveType<Native = Self>;

    /// The Arrow [`DataType`] for this element.
    #[must_use]
    fn data_type() -> DataType {
        Self::ArrowType::DATA_TYPE
    }
}

/// Encodes supported tensor element `DataType`s into a compact `u8` tag.
pub fn data_type_to_u8(data_type: &DataType) -> Result<u8, ArrowError> {
    match data_type {
        DataType::Boolean => Ok(1),
        DataType::Int8 => Ok(2),
        DataType::Int16 => Ok(3),
        DataType::Int32 => Ok(4),
        DataType::Int64 => Ok(5),
        DataType::UInt8 => Ok(6),
        DataType::UInt16 => Ok(7),
        DataType::UInt32 => Ok(8),
        DataType::UInt64 => Ok(9),
        DataType::Float16 => Ok(10),
        DataType::Float32 => Ok(11),
        DataType::Float64 => Ok(12),
        other => Err(ArrowError::InvalidArgumentError(format!(
            "Unsupported tensor element DataType: {other:?}"
        ))),
    }
}

/// Decodes a `u8` tag back into an Arrow `DataType`.
pub fn u8_to_data_type(code: u8) -> Result<DataType, ArrowError> {
    match code {
        1 => Ok(DataType::Boolean),
        2 => Ok(DataType::Int8),
        3 => Ok(DataType::Int16),
        4 => Ok(DataType::Int32),
        5 => Ok(DataType::Int64),
        6 => Ok(DataType::UInt8),
        7 => Ok(DataType::UInt16),
        8 => Ok(DataType::UInt32),
        9 => Ok(DataType::UInt64),
        10 => Ok(DataType::Float16),
        11 => Ok(DataType::Float32),
        12 => Ok(DataType::Float64),
        other => Err(ArrowError::InvalidArgumentError(format!(
            "Unknown tensor data_type code: {other}"
        ))),
    }
}

/// A family-specific array for the [`TensorFamily`].
#[derive(Debug, Clone)]
pub struct TensorFamilyArray {
    array: ArrayRef,
}

impl TensorFamilyArray {
    pub fn new_null(len: usize) -> Self {
        Self {
            array: Arc::new(StructArray::new_null(TENSOR_FIELDS.clone(), len)),
        }
    }

    pub fn try_new(
        data_types: UInt8Array,
        shapes: ListArray,
        values: LargeBinaryArray,
    ) -> AResult<Self> {
        assert!(
            data_types.len() == shapes.len() && shapes.len() == values.len(),
            "all arrays must have the same length"
        );

        let nulls = values.nulls().cloned();
        StructArray::try_new(
            TENSOR_FIELDS.clone(),
            vec![Arc::new(data_types), Arc::new(shapes), Arc::new(values)],
            nulls,
        )
        .map(|arr| Self {
            array: Arc::new(arr),
        })
    }

    pub fn data_types(&self) -> &UInt8Array {
        self.array.as_struct().column(0).as_primitive()
    }

    pub fn shapes(&self) -> &ListArray {
        self.array.as_struct().column(1).as_list()
    }

    pub fn values(&self) -> &LargeBinaryArray {
        self.array.as_struct().column(2).as_binary()
    }

    pub fn from_samples<S, D, T>(
        samples: &[Option<ArrayBase<S, D>>],
    ) -> Result<Self, Box<dyn Error + Send + Sync + 'static>>
    where
        S: Data<Elem = T>,
        D: Dimension,
        T: Clone + NdArrow + NoUninit,
    {
        if samples.is_empty() {
            let arr = TensorFamilyArrayBuilder::new(0).finish()?;
            return Ok(TensorFamilyArray::from_array_unchecked(Arc::new(arr)));
        };

        let mut builder = TensorFamilyArrayBuilder::new(samples.len());
        for sample in samples {
            if let Some(arr) = sample {
                let data_type = data_type_to_u8(&T::data_type())?;
                let shape = arr
                    .shape()
                    .to_vec()
                    .into_iter()
                    .map(|val| val as u64)
                    .collect::<Vec<_>>();

                let standard = arr.as_standard_layout();
                let elems: &[T] = standard.as_slice().ok_or("array is not contiguous")?;

                let raw_bytes: &[u8] = bytemuck::cast_slice(elems);

                builder.append_value(data_type, &shape, raw_bytes);
            } else {
                builder.append_null();
            }
        }

        let arr = builder.finish()?;
        Ok(TensorFamilyArray::from_array_unchecked(Arc::new(arr)))
    }
}

impl FamilyArray for TensorFamilyArray {
    type Family = TensorFamily;

    fn from_array_unchecked(array: ArrayRef) -> Self {
        Self { array }
    }

    fn inner_ref(&self) -> &ArrayRef {
        &self.array
    }

    fn into_array_ref(self) -> ArrayRef {
        self.array
    }

    fn pretty_print(&self) -> Result<StringArray, ArrowError> {
        let len = self.inner_ref().len();
        Ok((0..len)
            .map(|i| {
                if self.array.is_null(i) {
                    None
                } else {
                    let data_type_code = self.data_types().value(i);
                    let shape: Vec<u64> = self
                        .shapes()
                        .value(i)
                        .as_primitive::<UInt64Type>()
                        .values()
                        .to_vec();
                    let raw_bytes = self.values().value(i);
                    let typed_values = decode_tensor_values(data_type_code, raw_bytes).ok()?;
                    Some(format_tensor_row(data_type_code, &shape, &typed_values).ok()?)
                }
            })
            .collect::<StringArray>())
    }

    fn effective_boolean_value(&self) -> Result<BooleanArray, ArrowError> {
        let mut builder = BooleanBuilder::with_capacity(self.inner_ref().len());
        let values = self.data_types();
        for i in 0..values.len() {
            if values.is_null(i) {
                builder.append_null();
            } else {
                builder.append_value(!values.value(i).is_zero());
            }
        }
        Ok(builder.finish())
    }

    fn literal_data_types(&self) -> Result<StringArray, ArrowError> {
        let values = self.values();
        Ok(StringArray::from_iter_values(
            (0..values.len()).map(|_| TENSOR_LITERAL_URI),
        ))
    }

    fn cast_to_plain_term_array(&self) -> Result<PlainTermArray, ArrowError> {
        let values = self.pretty_print()?;
        let datatypes = self.literal_data_types()?;
        PlainTermArray::try_new_literals(
            values,
            datatypes,
            StringArray::new_null(self.inner_ref().len()),
            None,
        )
    }

    fn cast_to_sortable_bytes(&self) -> Result<BinaryArray, ArrowError> {
        let mut builder = GenericBinaryBuilder::<i32>::with_capacity(
            self.inner_ref().len(),
            self.inner_ref().len(),
        );
        let is_null = self.null_buffer();
        for i in 0..self.inner_ref().len() {
            if is_null.is_null(i) {
                builder.append_null();
            } else {
                builder.append_value(self.values().value(i));
            }
        }
        Ok(builder.finish())
    }
}

/// Returns a slice of `T` from `bytes` if byte length and alignment match,
/// or copies into an owned `Vec<T>` when alignment is insufficient.
pub fn bytes_to_typed_cow<'a, T: Pod>(bytes: &'a [u8]) -> Result<Cow<'a, [T]>, ArrowError> {
    let elem_size = size_of::<T>();
    if elem_size == 0 || bytes.len() % elem_size != 0 {
        return Err(ArrowError::InvalidArgumentError(format!(
            "Byte length {} is not a multiple of element size {elem_size}",
            bytes.len()
        )));
    }

    if let Ok(slice) = try_cast_slice::<u8, T>(bytes) {
        return Ok(Cow::Borrowed(slice));
    }

    // Fallback when `bytes.as_ptr()` is not aligned to `align_of::<T>()`.
    let count = bytes.len() / elem_size;
    let mut out = Vec::<T>::with_capacity(count);
    for chunk in bytes.chunks_exact(elem_size) {
        let mut val = std::mem::MaybeUninit::<T>::uninit();
        unsafe {
            std::ptr::copy_nonoverlapping(chunk.as_ptr(), val.as_mut_ptr().cast::<u8>(), elem_size);
            out.push(val.assume_init());
        }
    }
    Ok(Cow::Owned(out))
}

#[derive(Debug, Clone)]
pub enum TypedTensorValues<'a> {
    Bool(Vec<bool>),
    I8(Vec<i8>),
    I16(Cow<'a, [i16]>),
    I32(Cow<'a, [i32]>),
    I64(Cow<'a, [i64]>),
    U8(Vec<u8>),
    U16(Cow<'a, [u16]>),
    U32(Cow<'a, [u32]>),
    U64(Cow<'a, [u64]>),
    F32(Cow<'a, [f32]>),
    F64(Cow<'a, [f64]>),
}

impl Display for TypedTensorValues<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bool(v) => fmt_slice(f, v),
            Self::I8(v) => fmt_slice(f, v),
            Self::I16(v) => fmt_slice(f, v),
            Self::I32(v) => fmt_slice(f, v),
            Self::I64(v) => fmt_slice(f, v),
            Self::U8(v) => fmt_slice(f, v),
            Self::U16(v) => fmt_slice(f, v),
            Self::U32(v) => fmt_slice(f, v),
            Self::U64(v) => fmt_slice(f, v),
            Self::F32(v) => fmt_slice(f, v),
            Self::F64(v) => fmt_slice(f, v),
        }
    }
}

fn fmt_slice<T: Debug>(f: &mut Formatter<'_>, slice: &[T]) -> fmt::Result {
    f.write_str("[")?;
    for (idx, item) in slice.iter().enumerate() {
        if idx > 0 {
            f.write_str(", ")?;
        }
        write!(f, "{item:?}")?;
    }
    f.write_str("]")
}

pub fn format_tensor_row(
    data_type_code: u8,
    shape: &[u64],
    typed_values: &TypedTensorValues<'_>,
) -> Result<String, ArrowError> {
    let dt: DataType = u8_to_data_type(data_type_code)?;
    Ok(format!(
        "Tensor(dtype={dt:?}, shape={shape:?}, values={typed_values})",
    ))
}

pub fn decode_tensor_values<'a>(
    type_code: u8,
    raw_bytes: &'a [u8],
) -> Result<TypedTensorValues<'a>, ArrowError> {
    let dt = u8_to_data_type(type_code)?;
    match dt {
        DataType::Boolean => Ok(TypedTensorValues::Bool(
            raw_bytes.iter().map(|&b| b != 0).collect(),
        )),
        DataType::Int8 => Ok(TypedTensorValues::I8(
            raw_bytes.iter().map(|&b| b as i8).collect(),
        )),
        DataType::Int16 => Ok(TypedTensorValues::I16(bytes_to_typed_cow::<i16>(
            raw_bytes,
        )?)),
        DataType::Int32 => Ok(TypedTensorValues::I32(bytes_to_typed_cow::<i32>(
            raw_bytes,
        )?)),
        DataType::Int64 => Ok(TypedTensorValues::I64(bytes_to_typed_cow::<i64>(
            raw_bytes,
        )?)),
        DataType::UInt8 => Ok(TypedTensorValues::U8(raw_bytes.to_vec())),
        DataType::UInt16 => Ok(TypedTensorValues::U16(bytes_to_typed_cow::<u16>(
            raw_bytes,
        )?)),
        DataType::UInt32 => Ok(TypedTensorValues::U32(bytes_to_typed_cow::<u32>(
            raw_bytes,
        )?)),
        DataType::UInt64 => Ok(TypedTensorValues::U64(bytes_to_typed_cow::<u64>(
            raw_bytes,
        )?)),
        DataType::Float32 => Ok(TypedTensorValues::F32(bytes_to_typed_cow::<f32>(
            raw_bytes,
        )?)),
        DataType::Float64 => Ok(TypedTensorValues::F64(bytes_to_typed_cow::<f64>(
            raw_bytes,
        )?)),
        other => Err(ArrowError::InvalidArgumentError(format!(
            "Unsupported DataType in tensor decoder: {other:?}"
        ))),
    }
}

pub struct TensorFamilyArrayBuilder {
    data_types: UInt8Builder,
    shapes: ListBuilder<UInt64Builder>,
    values: LargeBinaryBuilder,
    nulls: NullBufferBuilder,
}

impl TensorFamilyArrayBuilder {
    pub fn new(capacity: usize) -> Self {
        Self {
            data_types: UInt8Builder::with_capacity(capacity),
            shapes: ListBuilder::with_capacity(UInt64Builder::new(), capacity),
            values: LargeBinaryBuilder::with_capacity(capacity, 0),
            nulls: NullBufferBuilder::new(capacity),
        }
    }

    /// Appends a single tensor row.
    /// `shape` is a slice of dimension sizes; `raw_bytes` is the tensor payload bytes
    pub fn append_value(&mut self, data_type: u8, shape: &[u64], raw_bytes: &[u8]) {
        self.data_types.append_value(data_type);

        let dims_builder = self.shapes.values();
        for &dim in shape {
            dims_builder.append_value(dim);
        }
        self.shapes.append(true);

        self.values.append_value(raw_bytes);
        self.nulls.append_non_null();
    }

    /// Appends a null tensor row while keeping non-nullable child columns valid.
    pub fn append_null(&mut self) {
        self.data_types.append_value(0);
        self.shapes.append(false);
        self.values.append_value(&[]);
        self.nulls.append_null();
    }

    pub fn len(&self) -> usize {
        self.nulls.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nulls.is_empty()
    }

    /// Consumes the builder and produces a `StructArray` with schema `TENSOR_FIELDS`.
    pub fn finish(mut self) -> Result<StructArray, ArrowError> {
        let data_types = self.data_types.finish();
        let shapes = self.shapes.finish();
        let values = self.values.finish();
        let nulls = self.nulls.finish();

        StructArray::try_new(
            TENSOR_FIELDS.clone(),
            vec![
                Arc::new(data_types) as ArrayRef,
                Arc::new(shapes) as ArrayRef,
                Arc::new(values) as ArrayRef,
            ],
            nulls,
        )
    }
}

//#[cfg(test)]
//mod tests {
//use super::*;
//use datafusion::arrow::record_batch::RecordBatch;
//use datafusion::arrow::util::pretty::pretty_format_batches;

//#[test]
//fn test_date_time_family_pretty_print() {
//let ts = Timestamp::new(Decimal::from(1000), Some(TimezoneOffset::new_unchecked(60)));
//let dt = DateTime::new(ts);

//let array = DateTimeArrayBuilder::new(
//UInt8Array::from(vec![DateTimeFamily::DATE_TIME_TYPE_ID]),
//Decimal128Array::from_iter_values(vec![i128::from_be_bytes(
//dt.timestamp().value().to_be_bytes(),
//)])
//.with_precision_and_scale(Decimal::PRECISION, Decimal::SCALE)
//.unwrap(),
//Int16Array::from(vec![Some(60)]),
//)
//.finish()
//.unwrap();

//let family_array = DateTimeFamilyArray::from_array_unchecked(array);
//let pretty = family_array.pretty_print().unwrap();
//let batch =
//RecordBatch::try_from_iter(vec![("pretty", Arc::new(pretty) as ArrayRef)]).unwrap();
//let formatted = pretty_format_batches(&[batch]).unwrap().to_string();

//insta::assert_snapshot!(formatted, @r"
//+---------------------------+
//| pretty                    |
//+---------------------------+
//| 0001-01-01T01:16:40+01:00 |
//+---------------------------+
//");
//}
//}
