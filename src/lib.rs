use anyhow::Context;
use decdnnf_rs::{
    semiring, Assumptions, D4Reader, DecisionDNNF, DecisionDNNFReader, DirectAccessEngine, Literal, ModelCounter, ModelEnumerator, ModelFinder, ModelSampler, OrderedDirectAccessEngine, Semiring, SemiringInteger,
};
use num_bigint::{BigInt, BigUint};
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyBool, PyDict, PyList, PyString},
};
use rand::Rng;
use rug::{Float, Integer};
use std::{
    fs::File,
    rc::Rc,
    str::FromStr,
    sync::{Arc, Mutex},
};

macro_rules! kwargs_value {
    ($kwargs:tt, $key:tt, $type:ty) => {
        if let Some(kwargs) = $kwargs
            && let Some(v) = kwargs.get_item($key)?
        {
            Some(v.extract::<Bound<'_, $type>>()?)
        } else {
            None
        }
    };
}

#[pyclass]
struct PyDecisionDNNF {
    ddnnf: Arc<Mutex<DecisionDNNF>>,
}

#[pymethods]
impl PyDecisionDNNF {
    #[new]
    fn new(path: &str) -> PyResult<Self> {
        let mut reader = D4Reader::default();
        <D4Reader as DecisionDNNFReader<File>>::set_do_not_check(&mut reader, true);
        let file = File::open(path)?;
        let ddnnf = reader.read(&file)?;
        Ok(ddnnf.into())
    }

    fn update_n_vars(&self, n_vars: usize) {
        self.ddnnf.lock().unwrap().update_n_vars(n_vars);
    }

    #[pyo3(signature = (**kwargs))]
    fn model<'py>(
        &self,
        py: Python<'py>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<Option<Bound<'py, PyList>>> {
        let ddnnf = self.ddnnf.lock().unwrap();
        let model_finder = ModelFinder::new(&ddnnf);
        let model = if let Some(assumptions) = kwargs_to_assumptions(&ddnnf, kwargs)? {
            model_finder.find_model_under_assumptions(assumptions.as_slice())
        } else {
            model_finder.find_model()
        };
        if let Some(m) = model {
            let isize_model = m.into_iter().map(isize::from).collect::<Vec<_>>();
            let py_model = PyList::new(py, &isize_model).unwrap();
            Ok(Some(py_model))
        } else {
            Ok(None)
        }
    }

    #[pyo3(signature = (callback, **kwargs))]
    fn enumerate_models(
        &self,
        py: Python,
        callback: Py<PyAny>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<()> {
        let ddnnf = self.ddnnf.lock().unwrap();
        let compact = kwargs_is_set(kwargs, "compact")?;
        let mut enumerator = ModelEnumerator::new(&ddnnf, compact);
        if let Some(assumptions) = kwargs_to_assumptions(&ddnnf, kwargs)? {
            enumerator.set_assumptions(Rc::new(assumptions));
        }
        while let Some(m) = enumerator.compute_next_model() {
            let model = m
                .iter()
                .map(|opt_l| opt_l.map(isize::from))
                .collect::<Vec<_>>();
            let py_model = PyList::new(py, &model).unwrap();
            callback.call1(py, (py_model,))?;
        }
        Ok(())
    }

    #[pyo3(signature = (semiring = "counting", dtype = "int", weights = None, **kwargs))]
    fn count_models<'py>(
        &self,
        py: Python<'py>,
        semiring: &str,
        dtype: &str,
        weights: Option<&Bound<'py, PyDict>>,
        kwargs: Option<&Bound<'py, PyDict>>,
    ) -> PyResult<Py<PyAny>> {
        let ddnnf = self.ddnnf.lock().unwrap();
        match dtype {
            "int" => {
                let mut counter = ModelCounter::<SemiringInteger>::new(&ddnnf, false);
                set_semiring_from_name(&mut counter, semiring)?;
                set_weights_integer(&mut counter, weights, ddnnf.n_vars())?;
                if let Some(assumptions) = kwargs_to_assumptions(&ddnnf, kwargs)? {
                    counter.set_assumptions(Rc::new(assumptions));
                }
                Ok(semiring_integer_to_py(py, counter.global_count()))
            }
            "float" => {
                let mut counter = ModelCounter::<Float>::new(&ddnnf, false);
                set_semiring_from_name(&mut counter, semiring)?;
                set_weights_float(&mut counter, weights, ddnnf.n_vars())?;
                if let Some(assumptions) = kwargs_to_assumptions(&ddnnf, kwargs)? {
                    counter.set_assumptions(Rc::new(assumptions));
                }
                let count = counter.global_count().to_f64();
                Ok(count.into_pyobject(py)?.into_any().unbind())
            }
            other => Err(PyValueError::new_err(format!(
                "unknown dtype: {other:?}; expected \"int\" or \"float\""
            ))),
        }
    }

    #[pyo3(signature = (index, callback, **kwargs))]
    fn direct_access(
        &self,
        py: Python,
        index: BigUint,
        callback: Py<PyAny>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<()> {
        let ddnnf = self.ddnnf.lock().unwrap();
        let lexico = kwargs_is_set(kwargs, "lexico")?;
        let mut counter = ModelCounter::new(&ddnnf, false);
        if let Some(assumptions) = kwargs_to_assumptions(&ddnnf, kwargs)? {
            counter.set_assumptions(Rc::new(assumptions));
        }
        let engine = direct_access_engine(&counter, lexico);
        let rug_index = Integer::from_str(index.to_str_radix(10).as_str())
            .context("while parsing model index")?;
        let model = engine(rug_index);
        let model = model
            .iter()
            .map(|opt_l| opt_l.map(isize::from))
            .collect::<Vec<_>>();
        let py_model = PyList::new(py, &model).unwrap();
        callback.call1(py, (py_model,))?;
        Ok(())
    }

    #[pyo3(signature = (n_samples, callback, **kwargs))]
    fn sampling(
        &self,
        py: Python,
        n_samples: BigUint,
        callback: Py<PyAny>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<()> {
        let ddnnf = self.ddnnf.lock().unwrap();
        let mut model_counter = ModelCounter::<SemiringInteger>::new(&ddnnf, false);
        if let Some(assumptions) = kwargs_to_assumptions(&ddnnf, kwargs)? {
            model_counter.set_assumptions(Rc::new(assumptions));
        }
        let param_n_samples = Integer::from_str(n_samples.to_str_radix(10).as_str())
            .context("while parsing model index")?;
        let mut n_samples = model_counter.global_count().as_finite_integer();
        if n_samples > param_n_samples {
            n_samples = param_n_samples;
        }
        let mut sampler = ModelSampler::new(&model_counter, n_samples);
        let seed_arg =
            kwargs_value!(kwargs, "seed", PyString).map(|pystr| pystr.extract::<String>());
        let seed = if let Some(s) = seed_arg {
            Integer::from_str_radix(&s?, 10).context("while parsing seed")?
        } else {
            Integer::from(rand::rng().next_u64())
        };
        sampler.set_seed(&seed);
        if kwargs_is_set(kwargs, "lexico")? {
            sampler.set_lexicographic_order();
        }
        while let Some(m) = sampler.compute_next_model() {
            let model = m
                .iter()
                .map(|opt_l| opt_l.map(isize::from))
                .collect::<Vec<_>>();
            let py_model = PyList::new(py, &model).unwrap();
            callback.call1(py, (py_model,))?;
        }
        Ok(())
    }
}

pub(crate) fn direct_access_engine<'a>(
    model_counter: &'a ModelCounter::<SemiringInteger>,
    lexico: bool,
) -> Box<dyn Fn(Integer) -> Vec<Option<Literal>> + 'a> {
    if lexico {
        let order = (1..=model_counter.ddnnf().n_vars())
            .map(|i| Literal::from(-isize::try_from(i).unwrap()))
            .collect::<Vec<_>>();
        let mut engine = OrderedDirectAccessEngine::new(model_counter.ddnnf(), order).unwrap();
        if let Some(assumptions) = model_counter.assumptions() {
            engine.set_assumptions(Rc::clone(&assumptions));
        }
        Box::new(move |i| {
            engine
                .model(i)
                .unwrap()
                .iter()
                .map(|l| Some(*l))
                .collect::<Vec<_>>()
        })
    } else {
        let engine = DirectAccessEngine::new(model_counter);
        Box::new(move |i| engine.model(i).unwrap())
    }
}

fn kwargs_to_assumptions(
    dnnf: &DecisionDNNF,
    kwargs: Option<&Bound<'_, PyDict>>,
) -> PyResult<Option<Assumptions>> {
    let assumptions = kwargs_value!(kwargs, "assumptions", PyList).map(|py_assumptions| {
        let assumptions = py_assumptions
            .iter()
            .map(|a| Literal::from(a.extract::<isize>().unwrap()))
            .collect::<Vec<_>>();
        Assumptions::new(dnnf.n_vars(), assumptions)
    });
    Ok(assumptions)
}

fn kwargs_is_set(kwargs: Option<&Bound<'_, PyDict>>, flag: &str) -> PyResult<bool> {
    Ok(kwargs_value!(kwargs, flag, PyBool).map(|pyb| pyb.extract::<bool>().unwrap()) == Some(true))
}

fn semiring_integer_to_py<'py>(py: Python<'py>, value: &SemiringInteger) -> Py<PyAny> {
    match value {
        SemiringInteger::MinusInfinity => f64::NEG_INFINITY
            .into_pyobject(py)
            .unwrap()
            .into_any()
            .unbind(),
        SemiringInteger::PlusInfinity => f64::INFINITY
            .into_pyobject(py)
            .unwrap()
            .into_any()
            .unbind(),
        SemiringInteger::Integer(n) => {
            let big_int = BigInt::from_str(n.to_string().as_str()).unwrap();
            big_int.into_pyobject(py).unwrap().into_any().unbind()
        }
    }
}

fn set_semiring_from_name<T: semiring::SemiringItemType>(
    counter: &mut ModelCounter<T>,
    name: &str,
) -> PyResult<()> {
    let semiring = match name {
        "counting" => semiring::counting_semiring(),
        "min-sum" => Semiring::new(semiring::min_monoid(), semiring::sum_monoid()),
        "max-sum" => Semiring::new(semiring::max_monoid(), semiring::sum_monoid()),
        "min-product" => Semiring::new(semiring::min_monoid(), semiring::product_monoid()),
        "max-product" => Semiring::new(semiring::max_monoid(), semiring::product_monoid()),
        other => {
            return Err(PyValueError::new_err(format!(
                "unknown semiring: {other:?}; expected one of \"counting\", \"min-sum\", \"max-sum\", \"min-product\", \"max-product\""
            )))
        }
    };
    counter.set_semiring(semiring)?;
    Ok(())
}

fn set_weights_integer(
    counter: &mut ModelCounter<SemiringInteger>,
    weights: Option<&Bound<'_, PyDict>>,
    n_vars: usize,
) -> PyResult<()> {
    let mut w = vec![None; n_vars << 1];
    if let Some(weights) = weights {
        for (lit, value) in weights.iter() {
            let lit: isize = lit.extract()?;
            let value: BigInt = value.extract()?;
            let value = Integer::from_str(value.to_str_radix(10).as_str())
                .context("while parsing a literal weight")?;
            w[Literal::from(lit).into_usize()] = Some(SemiringInteger::from(value));
        }
    }
    counter.set_weights(w)?;
    Ok(())
}

fn set_weights_float(
    counter: &mut ModelCounter<Float>,
    weights: Option<&Bound<'_, PyDict>>,
    n_vars: usize,
) -> PyResult<()> {
    let mut w = vec![None; n_vars << 1];
    if let Some(weights) = weights {
        for (lit, value) in weights.iter() {
            let lit: isize = lit.extract()?;
            let value: f64 = value.extract()?;
            w[Literal::from(lit).into_usize()] =
                Some(Float::with_val(semiring::FLOAT_PRECISION, value));
        }
    }
    counter.set_weights(w)?;
    Ok(())
}

impl From<DecisionDNNF> for PyDecisionDNNF {
    fn from(value: DecisionDNNF) -> Self {
        PyDecisionDNNF {
            ddnnf: Arc::new(Mutex::new(value)),
        }
    }
}

#[pymodule]
fn decdnnf_rs_py(_py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyDecisionDNNF>()?;
    Ok(())
}
