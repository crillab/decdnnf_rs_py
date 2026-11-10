import decdnnf_rs_py
import sys


def main(path, **kwargs):
    r"""
    Count the models of a Decision-DNNF

    :param path: the path to the file containing the Decision-DNNF
    :type path: str
    :param kwargs: see below

    :Keyword Arguments:
        * *n-vars* the effective number of variables (must be greater than or equal to the number of variables declared in the Decision-DNNF)
        * *assumptions* search for models containing all the literals (as integers) of this list
        * *semiring* the semiring used to count, one of ``counting``, ``min-sum``, ``max-sum``, ``min-product``, ``max-product``
        * *dtype* the item type used by the semiring, ``int`` or ``float``
        * *weights* the literal weights, as a comma-separated list of ``literal=weight``
    """
    ddnnf = decdnnf_rs_py.PyDecisionDNNF(path)
    if "n-vars" in kwargs:
        ddnnf.update_n_vars(int(kwargs["n-vars"]))
    new_kwargs = {}
    if "assumptions" in kwargs:
        str_lits = kwargs["assumptions"].split(',')
        new_kwargs["assumptions"] = [int(x) for x in str_lits]
    if "semiring" in kwargs:
        new_kwargs["semiring"] = kwargs["semiring"]
    if "dtype" in kwargs:
        new_kwargs["dtype"] = kwargs["dtype"]
    else:
        new_kwargs["dtype"] = "int"
    if "weights" in kwargs:
        weights = {}
        for lit_weight in kwargs["weights"].split(','):
            lit, weight = lit_weight.split('=')
            if new_kwargs["dtype"] == "int":
                weights[int(lit)] = int(weight)    
            else:
                weights[int(lit)] = float(weight)
        new_kwargs["weights"] = weights
    print(ddnnf.count_models(**new_kwargs))


if __name__ == '__main__':
    main(sys.argv[1], **dict(arg.split('=', 1) for arg in sys.argv[2:]))
